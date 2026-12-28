//! `DropDock`: a floating shelf that holds references to files.

mod commands;
pub mod error;
mod events;
pub mod filesystem;
pub mod persistence;
pub mod platform;
pub mod shelf;
pub mod state;

use std::{path::PathBuf, sync::mpsc, thread, time::Duration};

use tauri::{AppHandle, DragDropEvent, Emitter, Manager, RunEvent, Window, WindowEvent};

use crate::{
    error::{Error, Result},
    events::Tone,
    platform::{tray, window},
    state::{AddOutcome, AppState},
};

/// How long the window must rest before its position is written.
const SAVE_DELAY: Duration = Duration::from_millis(500);

const LOG_BYTES: u128 = 1024 * 1024;

/// Wakes the thread that saves window geometry.
struct GeometrySaver(mpsc::Sender<()>);

/// Starts the application and returns when the user exits.
///
/// # Panics
/// Panics if the desktop runtime cannot start, since there is no window to report it in.
pub fn run() {
    tauri::Builder::default()
        // Must be first, so a second launch stops before touching any data.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::show(app);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(LOG_BYTES)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            commands::initial_state,
            commands::refresh_shelf,
            commands::pick_files,
            commands::remove_items,
            commands::clear_shelf,
            commands::reveal_item,
            commands::start_drag,
            commands::thumbnail,
            commands::update_settings,
            commands::clear_thumbnails,
            commands::hide_shelf,
        ])
        .setup(|app| Ok(setup(app.handle())?))
        .on_window_event(on_window_event)
        .build(tauri::generate_context!())
        .expect("the desktop runtime should start")
        .run(|app, event| {
            if matches!(event, RunEvent::Exit)
                && let Some(state) = app.try_state::<AppState>()
                && let Err(error) = state.save_settings()
            {
                log::error!("settings not saved on exit: {error:?}");
            }
        });
}

fn setup(app: &AppHandle) -> Result<()> {
    // Local, not roaming: absolute paths only make sense on this machine.
    let state = AppState::load(&app.path().app_local_data_dir()?);
    let settings = state.settings();
    let thumbnails = state.thumbnails.clone();
    app.manage(state);
    app.manage(GeometrySaver(spawn_geometry_saver(app.clone())));

    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = thumbnails.prune() {
            log::warn!("thumbnail cache not trimmed: {error}");
        }
    });
    tray::create(app)?;
    if let Some(main) = app.get_webview_window(window::MAIN) {
        window::apply_theme(&main, settings.theme);
        window::apply_layout(&main, &settings)?;
        main.show()?;
    }
    Ok(())
}

fn on_window_event(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            window::hide(app);
        }
        WindowEvent::Moved(position) if window::remember_position(window, *position) => {
            request_geometry_save(app);
        }
        WindowEvent::Resized(size) if window::remember_size(window, *size) => {
            request_geometry_save(app);
        }
        WindowEvent::DragDrop(event) => on_drag_drop(app, event),
        _ => {}
    }
}

fn on_drag_drop(app: &AppHandle, event: &DragDropEvent) {
    if app.state::<AppState>().is_dragging_out() {
        return;
    }
    match event {
        // Dragged text and links arrive without paths.
        DragDropEvent::Enter { paths, .. } if !paths.is_empty() => {
            events::send(app.emit(events::DRAG_OVER, true));
        }
        DragDropEvent::Leave => events::send(app.emit(events::DRAG_OVER, false)),
        DragDropEvent::Drop { paths, .. } => {
            events::send(app.emit(events::DRAG_OVER, false));
            if !paths.is_empty() {
                let (app, paths) = (app.clone(), paths.clone());
                tauri::async_runtime::spawn(async move {
                    report(&app, add_files(&app, paths).await);
                });
            }
        }
        _ => {}
    }
}

/// Adds files, updates the interface and explains anything that was left out.
async fn add_files(app: &AppHandle, paths: Vec<PathBuf>) -> Result<()> {
    let outcome = blocking(app, move |state| state.add_files(paths)).await?;
    // Publish first: after a failed save the items are still on the shelf.
    publish(app).await?;
    if let Some((tone, text)) = describe(outcome?) {
        events::notify(app, tone, text);
    }
    Ok(())
}

fn describe(outcome: AddOutcome) -> Option<(Tone, String)> {
    match outcome {
        AddOutcome { rejected: 1, .. } => {
            Some((Tone::Error, "1 file could not be added.".to_owned()))
        }
        AddOutcome { rejected, .. } if rejected > 1 => {
            Some((Tone::Error, format!("{rejected} files could not be added.")))
        }
        AddOutcome {
            added: 0,
            duplicates,
            ..
        } if duplicates > 0 => Some((Tone::Info, "Already on the shelf.".to_owned())),
        _ => None,
    }
}

fn clear_from_tray(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        report(&app, commands::clear_shelf(app.clone()).await);
    });
}

fn report(app: &AppHandle, result: Result<()>) {
    if let Err(error) = result {
        log::error!("{error:?}");
        events::notify(app, Tone::Error, error.to_string());
    }
}

/// Sends the current shelf to the interface.
async fn publish(app: &AppHandle) -> Result<()> {
    let view = blocking(app, AppState::view).await?;
    events::send(app.emit(events::SHELF_CHANGED, view));
    Ok(())
}

/// Runs `work` where it may wait for the disk or use the CPU without freezing the window.
async fn blocking<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&AppState) -> T + Send + 'static,
) -> Result<T> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<AppState>()))
        .await
        .map_err(|error| {
            log::error!("background task failed: {error}");
            Error::Background
        })
}

fn request_geometry_save(app: &AppHandle) {
    if app.state::<GeometrySaver>().0.send(()).is_err() {
        log::warn!("the geometry saver has stopped");
    }
}

/// Moving a window produces a burst of events; this writes once it settles.
fn spawn_geometry_saver(app: AppHandle) -> mpsc::Sender<()> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        while receiver.recv().is_ok() {
            while receiver.recv_timeout(SAVE_DELAY).is_ok() {}
            if let Err(error) = app.state::<AppState>().save_settings() {
                log::error!("window position not saved: {error:?}");
            }
        }
    });
    sender
}
