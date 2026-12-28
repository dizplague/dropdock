use std::{fs, path::PathBuf};

use dropdock_lib::filesystem::ThumbnailCache;
use image::{GenericImageView, Rgb, RgbImage};
use tempfile::TempDir;

fn picture(dir: &TempDir, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.path().join(name);
    RgbImage::from_pixel(width, height, Rgb([200, 30, 30]))
        .save(&path)
        .unwrap();
    path
}

fn cache(dir: &TempDir) -> ThumbnailCache {
    ThumbnailCache::new(dir.path().join("cache"))
}

fn cached_files(dir: &TempDir) -> usize {
    fs::read_dir(dir.path().join("cache")).map_or(0, Iterator::count)
}

#[test]
fn thumbnails_fit_the_box_and_keep_proportions() {
    let dir = TempDir::new().unwrap();
    for name in ["a.png", "a.jpg", "a.bmp", "a.gif", "a.webp"] {
        let bytes = cache(&dir)
            .load(&picture(&dir, name, 960, 480))
            .expect(name);
        assert_eq!(
            image::load_from_memory(&bytes).unwrap().dimensions(),
            (176, 88),
            "{name}"
        );
    }
}

#[test]
fn small_images_are_not_enlarged() {
    let dir = TempDir::new().unwrap();
    let bytes = cache(&dir).load(&picture(&dir, "a.png", 16, 16)).unwrap();
    assert_eq!(
        image::load_from_memory(&bytes).unwrap().dimensions(),
        (16, 16)
    );
}

#[test]
fn results_are_cached_until_the_image_changes() {
    let dir = TempDir::new().unwrap();
    let file = picture(&dir, "a.png", 200, 200);
    let first = cache(&dir).load(&file).unwrap();
    assert_eq!(cache(&dir).load(&file).unwrap(), first);
    assert_eq!(cached_files(&dir), 1);

    picture(&dir, "a.png", 300, 100);
    assert_ne!(cache(&dir).load(&file).unwrap(), first);
}

#[test]
fn unreadable_images_fall_back_to_an_icon() {
    let dir = TempDir::new().unwrap();
    let fake = dir.path().join("fake.png");
    fs::write(&fake, "not an image").unwrap();
    assert!(cache(&dir).load(&fake).is_none());
    assert!(cache(&dir).load(&dir.path().join("missing.png")).is_none());
    assert!(cache(&dir).load(dir.path()).is_none());
}

#[test]
fn oversized_dimensions_are_refused_before_decoding() {
    let dir = TempDir::new().unwrap();
    assert!(
        cache(&dir)
            .load(&picture(&dir, "wide.png", 20_001, 1))
            .is_none()
    );
}

#[test]
fn pruning_enforces_the_limit_and_clearing_empties_the_cache() {
    let dir = TempDir::new().unwrap();
    for n in 1..=4 {
        cache(&dir)
            .load(&picture(&dir, &format!("{n}.png"), 100 * n, 100))
            .unwrap();
    }
    cache(&dir).prune().unwrap();
    assert_eq!(cached_files(&dir), 4);
    ThumbnailCache::with_limit(dir.path().join("cache"), 0)
        .prune()
        .unwrap();
    assert_eq!(cached_files(&dir), 0);

    cache(&dir).load(&dir.path().join("1.png")).unwrap();
    cache(&dir).clear().unwrap();
    assert_eq!(cached_files(&dir), 0);
    cache(&dir).clear().expect("clearing twice is fine");
}
