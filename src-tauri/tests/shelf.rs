//! Shelf behaviour through the same operations the interface uses.

use std::{fs, path::PathBuf};

use dropdock_lib::{
    error::Error,
    shelf::{ItemId, Shelf},
    state::AppState,
};
use tempfile::TempDir;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self {
            root: TempDir::new().expect("temp dir"),
        }
    }

    fn state(&self) -> AppState {
        AppState::load(&self.root.path().join("data"))
    }

    fn file(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.root.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("create folder");
        fs::write(&path, contents).expect("write file");
        path
    }
}

fn names(state: &AppState) -> Vec<String> {
    state.view().items.into_iter().map(|i| i.name).collect()
}

fn ids(state: &AppState) -> Vec<ItemId> {
    state.view().items.into_iter().map(|i| i.id).collect()
}

#[test]
fn collects_files_from_several_folders_in_order() {
    let fixture = Fixture::new();
    let state = fixture.state();
    state
        .add_files(vec![fixture.file("one/b.PNG", "12345")])
        .unwrap();
    state
        .add_files(vec![fixture.file("two/a.txt", "1")])
        .unwrap();

    let items = state.view().items;
    assert_eq!(names(&state), ["b.PNG", "a.txt"]);
    assert_eq!(items[0].extension.as_deref(), Some("png"));
    assert_eq!(items[0].size_bytes, 5);
    assert!(items[0].has_preview && !items[1].has_preview);
}

#[test]
fn keeps_one_reference_to_the_same_file() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let file = fixture.file("a.txt", "");
    let indirect = fixture.root.path().join(".").join("a.txt");

    let outcome = state
        .add_files(vec![file.clone(), file.clone(), indirect])
        .unwrap();
    assert_eq!((outcome.added, outcome.duplicates), (1, 2));
    assert_eq!(state.add_files(vec![file]).unwrap().duplicates, 1);
}

#[cfg(windows)]
#[test]
fn duplicate_detection_ignores_case_on_windows() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let file = fixture.file("a.txt", "");
    let upper = PathBuf::from(file.to_str().unwrap().to_uppercase());
    assert_eq!(state.add_files(vec![file, upper]).unwrap().added, 1);
}

#[test]
fn same_name_in_different_folders_is_not_a_duplicate() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let files = vec![fixture.file("one/a.txt", ""), fixture.file("two/a.txt", "")];
    assert_eq!(state.add_files(files).unwrap().added, 2);
}

#[test]
fn missing_files_are_rejected_without_losing_the_rest() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let missing = fixture.root.path().join("missing.txt");
    let outcome = state
        .add_files(vec![missing, fixture.file("a.txt", "")])
        .unwrap();
    assert_eq!((outcome.added, outcome.rejected), (1, 1));
}

#[test]
fn folders_can_be_collected() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let folder = fixture
        .file("project.v1/a.txt", "")
        .parent()
        .unwrap()
        .to_owned();
    state.add_files(vec![folder]).unwrap();
    let item = state.view().items.remove(0);
    assert!(item.is_dir);
    assert_eq!(item.extension, None);
}

#[test]
fn removing_and_clearing_never_touch_originals() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let files = vec![
        fixture.file("a.txt", "A"),
        fixture.file("b.txt", "B"),
        fixture.file("c.txt", "C"),
    ];
    let modified = |path: &PathBuf| fs::metadata(path).unwrap().modified().unwrap();
    let before: Vec<_> = files.iter().map(modified).collect();
    state.add_files(files.clone()).unwrap();

    assert_eq!(state.remove_items(&ids(&state)[1..2]).unwrap(), 1);
    assert_eq!(names(&state), ["a.txt", "c.txt"]);
    assert_eq!(state.clear_shelf().unwrap(), 2);
    assert!(names(&state).is_empty());

    assert_eq!(files.iter().map(modified).collect::<Vec<_>>(), before);
    assert_eq!(fs::read_to_string(&files[1]).unwrap(), "B");
}

#[test]
fn deleted_files_become_unavailable_and_can_be_removed() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let file = fixture.file("a.txt", "123");
    state.add_files(vec![file.clone()]).unwrap();
    fs::remove_file(&file).unwrap();

    let item = state.view().items.remove(0);
    assert!(!item.available);
    assert_eq!(item.size_bytes, 3, "the last known size is still shown");
    assert!(matches!(
        state.draggable_paths(&ids(&state)),
        Err(Error::Unavailable)
    ));
    assert_eq!(state.remove_items(&[item.id]).unwrap(), 1);
}

#[test]
fn a_drag_uses_shelf_order_and_skips_missing_files() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let files = vec![
        fixture.file("a.txt", ""),
        fixture.file("b.txt", ""),
        fixture.file("c.txt", ""),
    ];
    state.add_files(files.clone()).unwrap();
    fs::remove_file(&files[1]).unwrap();

    let mut requested = ids(&state);
    requested.reverse();
    let (paths, missing) = state.draggable_paths(&requested).unwrap();
    assert_eq!(paths, [files[0].clone(), files[2].clone()]);
    assert_eq!(missing, 1);
    assert_eq!(names(&state).len(), 3, "files stay on the shelf for reuse");
}

#[test]
fn only_one_drag_runs_at_a_time() {
    let state = Fixture::new().state();
    assert!(state.begin_drag());
    assert!(!state.begin_drag());
    state.end_drag();
    assert!(state.begin_drag());
}

#[test]
fn every_change_raises_the_revision() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let file = fixture.file("a.txt", "");
    let start = state.view().revision;
    state.add_files(vec![file.clone()]).unwrap();
    let added = state.view().revision;
    state.add_files(vec![file]).unwrap();
    assert!(added > start);
    assert_eq!(state.view().revision, added, "a duplicate changes nothing");
}

#[test]
fn unknown_items_are_reported() {
    let fixture = Fixture::new();
    let state = fixture.state();
    state.add_files(vec![fixture.file("a.txt", "")]).unwrap();
    let id = ids(&state).remove(0);
    state.clear_shelf().unwrap();
    assert!(matches!(state.path_of(&id), Err(Error::UnknownItem)));
    assert_eq!(state.remove_items(&[id]).unwrap(), 0);
}

#[test]
fn restoring_drops_duplicate_and_relative_entries() {
    let fixture = Fixture::new();
    let state = fixture.state();
    state.add_files(vec![fixture.file("a.txt", "")]).unwrap();
    let json = fs::read_to_string(fixture.root.path().join("data/shelf.json")).unwrap();
    let stored: serde_json::Value = serde_json::from_str(&json).unwrap();
    let item: dropdock_lib::shelf::ShelfItem =
        serde_json::from_value(stored["data"][0].clone()).unwrap();
    let mut relative = item.clone();
    relative.path = PathBuf::from("a.txt");
    let shelf = Shelf::restore(vec![item.clone(), item, relative]);
    assert_eq!(shelf.items().len(), 1);
}

#[test]
fn handles_one_hundred_files() {
    let fixture = Fixture::new();
    let state = fixture.state();
    let files = (0..100)
        .map(|n| fixture.file(&format!("{n}.txt"), ""))
        .collect();
    assert_eq!(state.add_files(files).unwrap().added, 100);
    assert_eq!(fixture.state().view().items.len(), 100);
}
