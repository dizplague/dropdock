//! The IPC surface. Commands take item IDs, never paths.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewWindow, ipc::Response};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::oneshot;

use crate::{
    add_files, blocking,
    error::{Error, Result},
    persistence::{AppSettings, Theme},
    platform::{drag_out, window as shelf_window},
    publish,
    shelf::ItemId,
    state::{AppState, ShelfView},
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialState {
    shelf: ShelfView,
    settings: SettingsView,
    notice: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    always_on_top: bool,
    theme: Theme,
    compact_mode: bool,
}

impl From<AppSettings> for SettingsView {
    fn from(settings: AppSettings) -> Self {
        Self {
            always_on_top: settings.always_on_top,
            theme: settings.theme,
            compact_mode: settings.compact_mode,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    always_on_top: Option<bool>,
    theme: Option<Theme>,
    compact_mode: Option<bool>,
}

#[derive(Serialize)]
pub struct DragOutcome {
    dropped: bool,
    missing: usize,
}

#[tauri::command]
pub async fn initial_state(app: AppHandle) -> Result<InitialState> {
    let shelf = blocking(&app, AppState::view).await?;
    let state = app.state::<AppState>();
    Ok(InitialState {
        shelf,
        settings: state.settings().into(),
        notice: state.startup_notice(),
    })
}

/// Re-checks which files still exist.
#[tauri::command]
pub async fn refresh_shelf(app: AppHandle) -> Result<()> {
    publish(&app).await
}

#[tauri::command]
pub async fn pick_files(app: AppHandle, window: WebviewWindow) -> Result<()> {
    let (sender, receiver) = oneshot::channel();
    app.dialog()
        .file()
        .set_title("Add files to DropDock")
        .set_parent(&window)
        .pick_files(move |files| {
            // The receiver only disappears when the app is closing.
            let _ = sender.send(files);
        });
    let Some(files) = receiver.await.map_err(|_| Error::Background)? else {
        return Ok(());
    };
    let paths = files
        .into_iter()
        .filter_map(|file| file.into_path().ok())
        .collect();
    add_files(&app, paths).await
}

#[tauri::command]
pub async fn remove_items(app: AppHandle, ids: Vec<ItemId>) -> Result<()> {
    let removed = blocking(&app, move |state| state.remove_items(&ids)).await?;
    publish(&app).await?;
    removed.map(drop)
}

#[tauri::command]
pub async fn clear_shelf(app: AppHandle) -> Result<()> {
    let removed = blocking(&app, AppState::clear_shelf).await?;
    publish(&app).await?;
    removed.map(drop)
}

#[tauri::command]
pub async fn reveal_item(app: AppHandle, id: ItemId) -> Result<()> {
    blocking(&app, move |state| {
        let path = state.path_of(&id)?;
        if !path.exists() {
            return Err(Error::Unavailable);
        }
        tauri_plugin_opener::reveal_item_in_dir(path).map_err(Error::Reveal)
    })
    .await?
}

/// Runs a native drag of the given items and resolves when it ends.
#[tauri::command]
pub async fn start_drag(
    app: AppHandle,
    window: WebviewWindow,
    ids: Vec<ItemId>,
) -> Result<DragOutcome> {
    let (paths, missing) = blocking(&app, move |state| state.draggable_paths(&ids)).await??;
    if !app.state::<AppState>().begin_drag() {
        return Ok(DragOutcome {
            dropped: false,
            missing: 0,
        });
    }
    let result = drag_out::run(&window, paths).await;
    // Queue the reset behind any drop event this drag left on the main thread.
    let handle = app.clone();
    let queued = app.run_on_main_thread(move || handle.state::<AppState>().end_drag());
    if queued.is_err() {
        app.state::<AppState>().end_drag();
    }
    Ok(DragOutcome {
        dropped: result?,
        missing,
    })
}

/// PNG bytes, or an empty body when a generic icon should be shown.
#[tauri::command]
pub async fn thumbnail(app: AppHandle, id: ItemId) -> Result<Response> {
    let state = app.state::<AppState>();
    let path = state.path_of(&id)?;
    let _slot = state
        .decode_slots
        .acquire()
        .await
        .map_err(|_| Error::Background)?;
    let bytes = blocking(&app, move |state| state.thumbnails.load(&path)).await?;
    Ok(Response::new(bytes.unwrap_or_default()))
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    window: WebviewWindow,
    patch: SettingsPatch,
) -> Result<SettingsView> {
    let state = app.state::<AppState>();
    let before = state.settings();
    let settings = state.change_settings(|settings| {
        settings.always_on_top = patch.always_on_top.unwrap_or(settings.always_on_top);
        settings.theme = patch.theme.unwrap_or(settings.theme);
        settings.compact_mode = patch.compact_mode.unwrap_or(settings.compact_mode);
    });
    if before.theme != settings.theme {
        shelf_window::apply_theme(&window, settings.theme);
    }
    if before.compact_mode != settings.compact_mode {
        shelf_window::apply_layout(&window, &settings)?;
    } else if before.always_on_top != settings.always_on_top {
        window.set_always_on_top(settings.always_on_top)?;
    }
    blocking(&app, AppState::save_settings).await??;
    Ok(settings.into())
}

#[tauri::command]
pub async fn clear_thumbnails(app: AppHandle) -> Result<()> {
    blocking(&app, |state| state.thumbnails.clear())
        .await?
        .map_err(Error::ClearCache)
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)] // Tauri injects the handle by value.
pub fn hide_shelf(app: AppHandle) {
    shelf_window::hide(&app);
}
