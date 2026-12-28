//! Typed errors. `Display` is the message shown to the user; the source chain is for logs.

use std::{io, path::PathBuf};

use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("DropDock could not save its data. Check that your disk is not full.")]
    Save {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("DropDock could not encode its data.")]
    Encode(#[from] serde_json::Error),
    #[error("This file is no longer on the shelf.")]
    UnknownItem,
    #[error("This file is no longer available. It may have been moved or deleted.")]
    Unavailable,
    #[error("The drag could not be started.")]
    Drag(#[from] drag::Error),
    #[error("The folder could not be opened.")]
    Reveal(#[source] tauri_plugin_opener::Error),
    #[error("The thumbnail cache could not be cleared.")]
    ClearCache(#[source] io::Error),
    #[error("The window could not be updated.")]
    Window(#[from] tauri::Error),
    #[error("A background task stopped unexpectedly.")]
    Background,
}

/// Commands reject with the user-facing message only; paths stay out of it.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        log::warn!("command failed: {self:?}");
        serializer.collect_str(self)
    }
}
