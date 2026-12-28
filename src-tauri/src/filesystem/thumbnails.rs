//! Size-capped thumbnail cache.

use std::{
    fs::{self, File, Metadata},
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, BufReader, Cursor},
    path::{Path, PathBuf},
    time::SystemTime,
};

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

/// Twice the largest size shown, so previews stay sharp at 200% scaling.
const THUMBNAIL_PX: u32 = 176;
const MAX_SOURCE_BYTES: u64 = 100 * 1024 * 1024;
const MAX_SOURCE_PX: u32 = 20_000;
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_CACHE_BYTES: u64 = 50 * 1024 * 1024;

const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

#[must_use]
pub fn is_supported_image(extension: Option<&str>) -> bool {
    extension.is_some_and(|ext| IMAGE_EXTENSIONS.contains(&ext))
}

#[derive(Debug, Clone)]
pub struct ThumbnailCache {
    dir: PathBuf,
    max_bytes: u64,
}

impl ThumbnailCache {
    #[must_use]
    pub const fn new(dir: PathBuf) -> Self {
        Self::with_limit(dir, MAX_CACHE_BYTES)
    }

    #[must_use]
    pub const fn with_limit(dir: PathBuf, max_bytes: u64) -> Self {
        Self { dir, max_bytes }
    }

    /// Returns PNG bytes, or `None` when a generic icon should be shown instead.
    ///
    /// Blocking and potentially slow; call it from the blocking pool.
    #[must_use]
    pub fn load(&self, source: &Path) -> Option<Vec<u8>> {
        let metadata = fs::metadata(source).ok()?;
        if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES || is_online_only(&metadata) {
            return None;
        }
        let cached = self.dir.join(cache_name(source, &metadata));
        if let Ok(bytes) = fs::read(&cached) {
            return Some(bytes);
        }
        let bytes = render(source)
            .inspect_err(|error| log::info!("no preview: {error}"))
            .ok()?;
        // The cache is an optimisation, so a failed write only costs time later.
        if let Err(error) = self.store(&cached, &bytes) {
            log::warn!("thumbnail not cached: {error}");
        }
        Some(bytes)
    }

    /// Deletes every cached thumbnail.
    ///
    /// # Errors
    /// Fails if the cache directory cannot be removed.
    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.dir) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Deletes the oldest thumbnails until the cache fits its limit.
    ///
    /// # Errors
    /// Fails if the cache directory cannot be read.
    pub fn prune(&self) -> io::Result<()> {
        let entries = match fs::read_dir(&self.dir) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            other => other?,
        };
        let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let metadata = entry.metadata().ok()?;
                let modified = metadata.modified().ok()?;
                metadata
                    .is_file()
                    .then(|| (modified, metadata.len(), entry.path()))
            })
            .collect();
        files.sort();
        let mut total: u64 = files.iter().map(|(_, len, _)| len).sum();
        for (_, len, path) in files {
            if total <= self.max_bytes {
                break;
            }
            fs::remove_file(path)?;
            total -= len;
        }
        Ok(())
    }

    fn store(&self, target: &Path, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        // Rename so that a concurrent reader never sees a partial file.
        let temporary = target.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        fs::write(&temporary, bytes)?;
        fs::rename(temporary, target)
    }
}

fn cache_name(source: &Path, metadata: &Metadata) -> String {
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    metadata.len().hash(&mut hasher);
    metadata.modified().ok().hash(&mut hasher);
    THUMBNAIL_PX.hash(&mut hasher);
    format!("{:016x}.png", hasher.finish())
}

fn render(source: &Path) -> image::ImageResult<Vec<u8>> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_PX);
    limits.max_image_height = Some(MAX_SOURCE_PX);
    limits.max_alloc = Some(MAX_DECODE_BYTES);

    // Trust the contents over the extension.
    let mut reader = ImageReader::new(BufReader::new(File::open(source)?)).with_guessed_format()?;
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut thumbnail = shrink(&DynamicImage::from_decoder(decoder)?);
    thumbnail.apply_orientation(orientation);

    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(thumbnail.into_rgba8()).write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}

/// Scales down to fit the thumbnail box; small images keep their size.
fn shrink(image: &DynamicImage) -> DynamicImage {
    if image.width() <= THUMBNAIL_PX && image.height() <= THUMBNAIL_PX {
        image.clone()
    } else {
        image.thumbnail(THUMBNAIL_PX, THUMBNAIL_PX)
    }
}

/// Reading a cloud placeholder would make Windows download the whole file.
#[cfg(windows)]
fn is_online_only(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x0004_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    metadata.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(not(windows))]
const fn is_online_only(_: &Metadata) -> bool {
    false
}
