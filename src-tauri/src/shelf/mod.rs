//! The shelf aggregate: an ordered set of file references. No I/O happens here.

mod item;

pub use item::{FileInfo, ItemId, ShelfItem};

use std::{collections::HashSet, path::Path};

/// Invariant: every item has a unique ID and a unique path.
#[derive(Debug, Default)]
pub struct Shelf {
    items: Vec<ShelfItem>,
    revision: u64,
}

impl Shelf {
    /// Rebuilds a shelf from storage, dropping entries that break the invariants.
    #[must_use]
    pub fn restore(items: Vec<ShelfItem>) -> Self {
        let mut ids = HashSet::with_capacity(items.len());
        let mut paths = HashSet::with_capacity(items.len());
        let items = items
            .into_iter()
            .filter(|item| {
                item.path.is_absolute()
                    && ids.insert(item.id.clone())
                    && paths.insert(path_key(&item.path))
            })
            .collect();
        Self { items, revision: 0 }
    }

    #[must_use]
    pub fn items(&self) -> &[ShelfItem] {
        &self.items
    }

    /// Increases with every change, so readers can discard older snapshots.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    #[must_use]
    pub fn find(&self, id: &ItemId) -> Option<&ShelfItem> {
        self.items.iter().find(|item| &item.id == id)
    }

    /// Adds files that are not on the shelf yet and returns how many were new.
    pub fn add(&mut self, files: Vec<FileInfo>, added_at: u64) -> usize {
        let mut known: HashSet<String> = self.items.iter().map(|i| path_key(&i.path)).collect();
        let before = self.items.len();
        self.items.extend(
            files
                .into_iter()
                .filter(|file| known.insert(path_key(&file.path)))
                .map(|file| ShelfItem::new(file, added_at)),
        );
        let added = self.items.len() - before;
        self.touch(added > 0);
        added
    }

    /// Removes references and returns how many were removed. Unknown IDs are ignored.
    pub fn remove(&mut self, ids: &[ItemId]) -> usize {
        let ids: HashSet<&ItemId> = ids.iter().collect();
        let before = self.items.len();
        self.items.retain(|item| !ids.contains(&item.id));
        let removed = before - self.items.len();
        self.touch(removed > 0);
        removed
    }

    pub fn clear(&mut self) -> usize {
        let removed = self.items.len();
        self.items.clear();
        self.touch(removed > 0);
        removed
    }

    /// The requested items in shelf order, whatever order the IDs came in.
    #[must_use]
    pub fn select(&self, ids: &[ItemId]) -> Vec<&ShelfItem> {
        let ids: HashSet<&ItemId> = ids.iter().collect();
        self.items
            .iter()
            .filter(|item| ids.contains(&item.id))
            .collect()
    }

    const fn touch(&mut self, changed: bool) {
        if changed {
            self.revision += 1;
        }
    }
}

/// Identity of a path for duplicate detection. Windows paths ignore case.
fn path_key(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text.into_owned()
    }
}
