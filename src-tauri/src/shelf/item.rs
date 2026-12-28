use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemId(String);

impl ItemId {
    fn generate() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

/// What the filesystem reported about a file when it was added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileInfo {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub is_dir: bool,
}

/// A reference to a file. The file's contents are never copied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfItem {
    pub id: ItemId,
    pub path: PathBuf,
    pub name: String,
    pub extension: Option<String>,
    pub size_bytes: u64,
    #[serde(default)]
    pub is_dir: bool,
    /// Seconds since the Unix epoch.
    pub added_at: u64,
}

impl ShelfItem {
    pub(super) fn new(file: FileInfo, added_at: u64) -> Self {
        // A drive root such as `D:\` has no file name, so show the path itself.
        let name = file.path.file_name().map_or_else(
            || file.path.to_string_lossy().into_owned(),
            |name| name.to_string_lossy().into_owned(),
        );
        let extension = if file.is_dir {
            None
        } else {
            file.path
                .extension()
                .map(|ext| ext.to_string_lossy().to_lowercase())
        };
        Self {
            id: ItemId::generate(),
            path: file.path,
            name,
            extension,
            size_bytes: file.size_bytes,
            is_dir: file.is_dir,
            added_at,
        }
    }
}
