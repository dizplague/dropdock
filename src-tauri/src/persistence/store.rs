use std::{
    fs::{self, File},
    io::{self, Write},
    marker::PhantomData,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::error::{Error, Result};

const VERSION: u32 = 1;

#[derive(Serialize)]
struct EnvelopeRef<'data, T> {
    version: u32,
    data: &'data T,
}

#[derive(Deserialize)]
struct Envelope<T> {
    version: u32,
    data: T,
}

/// Outcome of reading a stored value.
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded<T> {
    /// Nothing was stored yet.
    Empty,
    Found(T),
    /// The main file was unusable, and this is the previous version.
    Recovered(T),
    /// Neither the file nor its backup could be used.
    Lost,
}

/// One value of type `T` in one JSON file.
///
/// Callers must serialise calls to `save`; the app does so by saving under the state lock.
#[derive(Debug)]
pub struct JsonStore<T> {
    path: PathBuf,
    _value: PhantomData<fn(&T)>,
}

impl<T> JsonStore<T> {
    #[must_use]
    pub const fn new(path: PathBuf) -> Self {
        Self {
            path,
            _value: PhantomData,
        }
    }

    fn sibling(&self, extension: &str) -> PathBuf {
        self.path.with_extension(extension)
    }
}

impl<T: Serialize> JsonStore<T> {
    /// Replaces the stored value. A crash at any point leaves a loadable file behind.
    ///
    /// # Errors
    /// Fails if the value cannot be encoded or written.
    pub fn save(&self, data: &T) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&EnvelopeRef {
            version: VERSION,
            data,
        })?;
        self.write(&bytes).map_err(|source| Error::Save {
            path: self.path.clone(),
            source,
        })
    }

    fn write(&self, bytes: &[u8]) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = self.sibling("tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        rename_if_present(&self.path, &self.sibling("bak"))?;
        fs::rename(temporary, &self.path)
    }
}

impl<T: DeserializeOwned> JsonStore<T> {
    /// Reads the stored value, falling back to the previous version.
    #[must_use]
    pub fn load(&self) -> Loaded<T> {
        let main = read::<T>(&self.path);
        let main_missing = matches!(&main, Err(error) if error.kind() == io::ErrorKind::NotFound);
        match main {
            Ok(value) => return Loaded::Found(value),
            Err(error) if !main_missing => {
                log::error!("could not read {}: {error}", self.path.display());
                // Keep the damaged file for inspection and out of the next backup.
                if is_damaged(&error) {
                    let kept = rename_if_present(&self.path, &self.sibling("corrupt"));
                    if let Err(error) = kept {
                        log::warn!("could not set the damaged file aside: {error}");
                    }
                }
            }
            Err(_) => {}
        }
        match read(&self.sibling("bak")) {
            Ok(value) => Loaded::Recovered(value),
            Err(error) if main_missing && error.kind() == io::ErrorKind::NotFound => Loaded::Empty,
            Err(_) => Loaded::Lost,
        }
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    let envelope: Envelope<T> = serde_json::from_slice(&fs::read(path)?)?;
    if envelope.version == VERSION {
        Ok(envelope.data)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("unsupported version {}", envelope.version),
        ))
    }
}

/// Truncated JSON reports `UnexpectedEof`; any other malformed content is `InvalidData`.
fn is_damaged(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
    )
}

fn rename_if_present(from: &Path, to: &Path) -> io::Result<()> {
    match fs::rename(from, to) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
