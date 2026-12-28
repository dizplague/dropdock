use tauri::{
    AppHandle, Emitter,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use super::window;
use crate::events;

const TOGGLE: &str = "toggle";
const CLEAR: &str = "clear";
const SETTINGS: &str = "settings";
const EXIT: &str = "exit";

/// Adds the tray icon and its menu.
///
/// # Errors
/// Fails if the system refuses the icon or menu.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, TOGGLE, "Show/hide shelf", true, None::<&str>)?,
            &MenuItem::with_id(app, CLEAR, "Clear shelf", true, None::<&str>)?,
            &MenuItem::with_id(app, SETTINGS, "Settings", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, EXIT, "Exit DropDock", true, None::<&str>)?,
        ],
    )?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("DropDock")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            TOGGLE => window::toggle(app),
            CLEAR => crate::clear_from_tray(app),
            SETTINGS => {
                window::show(app);
                events::send(app.emit(events::OPEN_SETTINGS, ()));
            }
            EXIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::toggle(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
