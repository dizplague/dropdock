use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Theme as WindowTheme,
    WebviewWindow, Window,
    window::{Effect, EffectsBuilder},
};
use tauri_plugin_notification::NotificationExt;

use super::placement::{Screen, place};
use crate::{
    error::Result,
    persistence::{AppSettings, Theme},
    state::AppState,
};

pub const MAIN: &str = "main";
const COMPACT_SIZE: (f64, f64) = (176.0, 184.0);

/// Applies the saved size, position and stacking.
///
/// # Errors
/// Fails if the window rejects a change.
pub fn apply_layout(window: &WebviewWindow, settings: &AppSettings) -> Result<()> {
    let (width, height) = if settings.compact_mode {
        COMPACT_SIZE
    } else {
        (settings.window_width, settings.window_height)
    };
    let minimum = if settings.compact_mode {
        COMPACT_SIZE
    } else {
        (AppSettings::MIN_WIDTH, AppSettings::MIN_HEIGHT)
    };
    window.set_always_on_top(settings.always_on_top)?;

    // Move first: the target monitor's scale decides the physical size.
    let saved = settings.window_x.zip(settings.window_y);
    if let Some((x, y)) = place(saved, (width, height), &screens(window)?) {
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    window.set_min_size(Some(LogicalSize::new(minimum.0, minimum.1)))?;
    window.set_size(LogicalSize::new(width, height))?;
    window.set_resizable(!settings.compact_mode)?;
    Ok(())
}

/// Applies the theme to everything Windows draws: the blur behind the shelf and native dialogs.
pub fn apply_theme(window: &WebviewWindow, theme: Theme) {
    let native = match theme {
        Theme::Glass | Theme::System => None,
        Theme::Light => Some(WindowTheme::Light),
        Theme::Dark => Some(WindowTheme::Dark),
    };
    let effects =
        (theme == Theme::Glass).then(|| EffectsBuilder::new().effect(Effect::Acrylic).build());
    // Cosmetic only: the interface stays readable without either of them.
    if let Err(error) = window
        .set_theme(native)
        .and_then(|()| window.set_effects(effects))
    {
        log::warn!("theme not fully applied: {error}");
    }
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let shown = window
            .show()
            .and_then(|()| window.unminimize())
            .and_then(|()| window.set_focus());
        if let Err(error) = shown {
            log::error!("could not show the shelf: {error}");
        }
    }
}

pub fn toggle(app: &AppHandle) {
    let visible = app.get_webview_window(MAIN).is_some_and(|window| {
        window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false)
    });
    if visible { hide(app) } else { show(app) }
}

/// Hides the shelf to the tray, explaining it the first time.
pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN)
        && let Err(error) = window.hide()
    {
        log::error!("could not hide the shelf: {error}");
        return;
    }
    let state = app.state::<AppState>();
    if state.settings().tray_hint_shown {
        return;
    }
    state.change_settings(|settings| settings.tray_hint_shown = true);
    if let Err(error) = state.save_settings() {
        log::warn!("{error}: {error:?}");
    }
    let shown = app
        .notification()
        .builder()
        .title("DropDock is still running")
        .body("Click the tray icon to show the shelf again.")
        .show();
    if let Err(error) = shown {
        log::warn!("notification failed: {error}");
    }
}

/// Remembers a move in memory. Returns whether anything needs saving.
pub fn remember_position(window: &Window, position: PhysicalPosition<i32>) -> bool {
    // Windows parks minimised windows at -32000.
    if !is_on_screen(window) {
        return false;
    }
    window.state::<AppState>().change_settings(|settings| {
        settings.window_x = Some(position.x);
        settings.window_y = Some(position.y);
    });
    true
}

/// Remembers the size of the expanded view in memory. Returns whether anything needs saving.
pub fn remember_size(window: &Window, size: PhysicalSize<u32>) -> bool {
    let state = window.state::<AppState>();
    if !is_on_screen(window) || state.settings().compact_mode {
        return false;
    }
    let Ok(scale) = window.scale_factor() else {
        return false;
    };
    let size = size.to_logical::<f64>(scale);
    state.change_settings(|settings| {
        settings.window_width = size.width.max(AppSettings::MIN_WIDTH);
        settings.window_height = size.height.max(AppSettings::MIN_HEIGHT);
    });
    true
}

fn is_on_screen(window: &Window) -> bool {
    window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true)
}

/// Work areas of all monitors, the primary one first.
fn screens(window: &WebviewWindow) -> Result<Vec<Screen>> {
    let primary = window.primary_monitor()?.map(|m| *m.position());
    let mut monitors = window.available_monitors()?;
    monitors.sort_by_key(|monitor| Some(*monitor.position()) != primary);
    Ok(monitors
        .iter()
        .map(|monitor| {
            let area = monitor.work_area();
            Screen {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width.cast_signed(),
                height: area.size.height.cast_signed(),
                scale: monitor.scale_factor(),
            }
        })
        .collect())
}
