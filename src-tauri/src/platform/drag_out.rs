//! Native outgoing file drags.

use std::path::PathBuf;

use drag::{DragItem, DragMode, DragResult, Image, Options};
use tauri::WebviewWindow;
use tokio::sync::mpsc;

use crate::error::{Error, Result};

const DRAG_ICON: &[u8] = include_bytes!("../../icons/drag.png");

/// Drags `paths` out of `window` and waits for the drop. Returns whether it was accepted.
///
/// Only a copy is ever offered, so no destination can move or delete the originals.
///
/// # Errors
/// Fails if the system cannot start the drag.
pub async fn run(window: &WebviewWindow, paths: Vec<PathBuf>) -> Result<bool> {
    // Unbounded because the callback is a synchronous `Fn` on the main thread.
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let source = window.clone();
    // OLE needs the window's own thread. On Windows this blocks it until the drop,
    // while a nested message loop keeps the interface alive.
    window.run_on_main_thread(move || {
        let on_drop = sender.clone();
        let started = drag::start_drag(
            &source,
            DragItem::Files(paths),
            Image::Raw(DRAG_ICON.to_vec()),
            move |result, _| {
                // The receiver only disappears when the app is closing.
                let _ = on_drop.send(Ok(matches!(result, DragResult::Dropped)));
            },
            Options {
                mode: DragMode::Copy,
                ..Options::default()
            },
        );
        if let Err(error) = started {
            let _ = sender.send(Err(Error::from(error)));
        }
    })?;
    receiver.recv().await.ok_or(Error::Background)?
}
