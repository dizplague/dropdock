//! Read-only access to the user's files. Nothing here writes to, moves or deletes an original.

mod thumbnails;

pub use thumbnails::{ThumbnailCache, is_supported_image};

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::shelf::FileInfo;

/// Reads the metadata needed to put `path` on the shelf.
///
/// # Errors
/// Fails if the file is missing or unreadable, or if its path is not valid
/// Unicode and so could not be saved as JSON.
pub fn inspect(path: &Path) -> io::Result<FileInfo> {
    // Lexical only: resolving links or mapped drives would change what the user picked.
    let path = std::path::absolute(path)?;
    if path.to_str().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not valid Unicode",
        ));
    }
    let metadata = fs::metadata(&path)?;
    Ok(FileInfo {
        size_bytes: if metadata.is_dir() { 0 } else { metadata.len() },
        is_dir: metadata.is_dir(),
        path,
    })
}

/// Splits `paths` into usable files and the number that could not be read.
#[must_use]
pub fn inspect_all(paths: Vec<PathBuf>) -> (Vec<FileInfo>, usize) {
    let total = paths.len();
    let files: Vec<FileInfo> = paths
        .into_iter()
        .filter_map(|path| {
            inspect(&path)
                .inspect_err(|error| log::warn!("skipped a file: {error}"))
                .ok()
        })
        .collect();
    let rejected = total - files.len();
    (files, rejected)
}
