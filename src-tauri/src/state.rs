//! Shared application state and the operations on it. Independent of Tauri.

use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tokio::sync::Semaphore;

use crate::{
    error::{Error, Result},
    filesystem::{self, ThumbnailCache},
    persistence::{AppSettings, JsonStore, Loaded},
    shelf::{ItemId, Shelf, ShelfItem},
};

/// Large photos need hundreds of megabytes to decode, so only a few run at once.
const PARALLEL_DECODES: usize = 2;

/// What the interface knows about one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemView {
    pub id: ItemId,
    pub name: String,
    pub extension: Option<String>,
    pub location: String,
    pub size_bytes: u64,
    pub is_dir: bool,
    pub available: bool,
    pub has_preview: bool,
    /// Modification time in milliseconds; a change means the preview is outdated.
    pub modified: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShelfView {
    pub revision: u64,
    pub items: Vec<ItemView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddOutcome {
    pub added: usize,
    pub duplicates: usize,
    pub rejected: usize,
}

/// Lock order: `shelf` and `settings` are never held together.
pub struct AppState {
    shelf: Mutex<Shelf>,
    shelf_store: JsonStore<Vec<ShelfItem>>,
    settings: Mutex<AppSettings>,
    settings_store: JsonStore<AppSettings>,
    pub thumbnails: ThumbnailCache,
    pub decode_slots: Semaphore,
    /// Set while files are being dragged out, so a drop back onto the shelf is ignored.
    dragging_out: AtomicBool,
    startup_notice: Option<&'static str>,
}

impl AppState {
    /// Loads everything stored in `dir`. Damaged data never prevents startup.
    #[must_use]
    pub fn load(dir: &Path) -> Self {
        let shelf_store = JsonStore::new(dir.join("shelf.json"));
        let (items, startup_notice) = match shelf_store.load() {
            Loaded::Empty => (Vec::new(), None),
            Loaded::Found(items) => (items, None),
            Loaded::Recovered(items) => {
                (items, Some("The shelf was restored from its last backup."))
            }
            Loaded::Lost => (
                Vec::new(),
                Some(
                    "The saved shelf was damaged and could not be restored. Your files are not affected.",
                ),
            ),
        };
        let settings_store = JsonStore::<AppSettings>::new(dir.join("settings.json"));
        let settings = match settings_store.load() {
            Loaded::Found(settings) | Loaded::Recovered(settings) => settings.sanitized(),
            Loaded::Empty | Loaded::Lost => AppSettings::default(),
        };
        Self {
            shelf: Mutex::new(Shelf::restore(items)),
            shelf_store,
            settings: Mutex::new(settings),
            settings_store,
            thumbnails: ThumbnailCache::new(dir.join("thumbnails")),
            decode_slots: Semaphore::new(PARALLEL_DECODES),
            dragging_out: AtomicBool::new(false),
            startup_notice,
        }
    }

    #[must_use]
    pub const fn startup_notice(&self) -> Option<&'static str> {
        self.startup_notice
    }

    /// Adds references to `paths`. Blocking.
    ///
    /// # Errors
    /// Fails if the shelf could not be saved; the items stay on it for this session.
    pub fn add_files(&self, paths: Vec<PathBuf>) -> Result<AddOutcome> {
        // Inspect before locking: a slow network drive must not stall the shelf.
        let (files, rejected) = filesystem::inspect_all(paths);
        let found = files.len();
        let added = self.change_shelf(|shelf| shelf.add(files, now()))?;
        Ok(AddOutcome {
            added,
            duplicates: found - added,
            rejected,
        })
    }

    /// Removes references only; the files themselves are untouched.
    ///
    /// # Errors
    /// Fails if the shelf could not be saved.
    pub fn remove_items(&self, ids: &[ItemId]) -> Result<usize> {
        self.change_shelf(|shelf| shelf.remove(ids))
    }

    /// Removes every reference; the files themselves are untouched.
    ///
    /// # Errors
    /// Fails if the shelf could not be saved.
    pub fn clear_shelf(&self) -> Result<usize> {
        self.change_shelf(Shelf::clear)
    }

    /// The shelf as it is on disk right now. Blocking.
    #[must_use]
    pub fn view(&self) -> ShelfView {
        let (revision, items) = {
            let shelf = lock(&self.shelf);
            (shelf.revision(), shelf.items().to_vec())
        };
        ShelfView {
            revision,
            items: items.into_iter().map(view_item).collect(),
        }
    }

    /// # Errors
    /// Fails if the item was removed in the meantime.
    pub fn path_of(&self, id: &ItemId) -> Result<PathBuf> {
        lock(&self.shelf)
            .find(id)
            .map(|item| item.path.clone())
            .ok_or(Error::UnknownItem)
    }

    /// Paths that can be dragged now, and how many of the requested ones are missing. Blocking.
    ///
    /// # Errors
    /// Fails if none of the files is available.
    pub fn draggable_paths(&self, ids: &[ItemId]) -> Result<(Vec<PathBuf>, usize)> {
        let paths: Vec<PathBuf> = lock(&self.shelf)
            .select(ids)
            .into_iter()
            .map(|item| item.path.clone())
            .collect();
        let requested = paths.len();
        let available: Vec<PathBuf> = paths.into_iter().filter(|path| path.exists()).collect();
        if available.is_empty() {
            return Err(Error::Unavailable);
        }
        let missing = requested - available.len();
        Ok((available, missing))
    }

    #[must_use]
    pub fn settings(&self) -> AppSettings {
        lock(&self.settings).clone()
    }

    /// Changes settings in memory only; follow with [`Self::save_settings`].
    pub fn change_settings(&self, change: impl FnOnce(&mut AppSettings)) -> AppSettings {
        let mut settings = lock(&self.settings);
        change(&mut settings);
        settings.clone()
    }

    /// # Errors
    /// Fails if the settings could not be written.
    pub fn save_settings(&self) -> Result<()> {
        // Holding the lock keeps two saves from interleaving.
        let settings = lock(&self.settings);
        self.settings_store.save(&settings)
    }

    #[must_use]
    pub fn is_dragging_out(&self) -> bool {
        self.dragging_out.load(Ordering::Acquire)
    }

    /// Returns `false` if a drag was already running.
    pub fn begin_drag(&self) -> bool {
        !self.dragging_out.swap(true, Ordering::AcqRel)
    }

    pub fn end_drag(&self) {
        self.dragging_out.store(false, Ordering::Release);
    }

    fn change_shelf(&self, change: impl FnOnce(&mut Shelf) -> usize) -> Result<usize> {
        let mut shelf = lock(&self.shelf);
        let count = change(&mut shelf);
        if count > 0 {
            // Saving under the lock keeps file contents in revision order.
            self.shelf_store.save(&shelf.items().to_vec())?;
        }
        Ok(count)
    }
}

fn view_item(item: ShelfItem) -> ItemView {
    let metadata = std::fs::metadata(&item.path).ok();
    let modified = metadata
        .as_ref()
        .and_then(|m| m.modified().ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |age| u64::try_from(age.as_millis()).unwrap_or(u64::MAX));
    ItemView {
        size_bytes: metadata
            .as_ref()
            .filter(|m| m.is_file())
            .map_or(item.size_bytes, std::fs::Metadata::len),
        available: metadata.is_some(),
        has_preview: !item.is_dir && filesystem::is_supported_image(item.extension.as_deref()),
        location: item.path.to_string_lossy().into_owned(),
        id: item.id,
        name: item.name,
        extension: item.extension,
        is_dir: item.is_dir,
        modified,
    }
}

/// The guarded values stay consistent even if a holder panicked, so poisoning is ignored.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}
