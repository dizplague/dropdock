//! Events sent to the interface.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub const SHELF_CHANGED: &str = "shelf-changed";
pub const DRAG_OVER: &str = "drag-over";
pub const OPEN_SETTINGS: &str = "open-settings";
const NOTICE: &str = "notice";

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Info,
    Error,
}

#[derive(Debug, Clone, Serialize)]
struct Notice {
    tone: Tone,
    text: String,
}

pub fn notify(app: &AppHandle, tone: Tone, text: impl Into<String>) {
    let text = text.into();
    send(app.emit(NOTICE, Notice { tone, text }));
}

/// Logs a failed emit; the interface catches up with the next snapshot.
pub fn send(result: tauri::Result<()>) {
    if let Err(error) = result {
        log::warn!("event not delivered: {error}");
    }
}
