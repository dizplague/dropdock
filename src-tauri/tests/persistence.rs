use std::fs;

use dropdock_lib::{
    persistence::{AppSettings, JsonStore, Loaded, Theme},
    state::AppState,
};
use tempfile::TempDir;

fn store(dir: &TempDir) -> JsonStore<Vec<u32>> {
    JsonStore::new(dir.path().join("nested/value.json"))
}

#[test]
fn a_first_run_is_empty() {
    let dir = TempDir::new().unwrap();
    assert_eq!(store(&dir).load(), Loaded::Empty);
}

#[test]
fn values_survive_a_restart() {
    let dir = TempDir::new().unwrap();
    store(&dir).save(&vec![1]).unwrap();
    store(&dir).save(&vec![1, 2]).unwrap();
    assert_eq!(store(&dir).load(), Loaded::Found(vec![1, 2]));
}

#[test]
fn damaged_files_fall_back_to_the_backup_and_never_replace_it() {
    // Truncated, not JSON, empty, wrong shape, from a newer version.
    for damage in [
        r#"{"version":1,"data":[1"#,
        "garbage",
        "",
        r#"{"version":1,"data":"x"}"#,
        r#"{"version":99,"data":[9]}"#,
    ] {
        let dir = TempDir::new().unwrap();
        let folder = dir.path().join("nested");
        store(&dir).save(&vec![1]).unwrap();
        store(&dir).save(&vec![2]).unwrap();
        fs::write(folder.join("value.json"), damage).unwrap();

        assert_eq!(store(&dir).load(), Loaded::Recovered(vec![1]), "{damage}");
        assert_eq!(
            fs::read_to_string(folder.join("value.corrupt")).unwrap(),
            damage
        );

        store(&dir).save(&vec![3]).unwrap();
        let backup = fs::read_to_string(folder.join("value.bak")).unwrap();
        assert!(backup.contains('1'), "good backup kept after {damage}");
        assert_eq!(store(&dir).load(), Loaded::Found(vec![3]));
    }
}

#[test]
fn a_crash_between_the_two_renames_is_recovered() {
    let dir = TempDir::new().unwrap();
    store(&dir).save(&vec![7]).unwrap();
    let folder = dir.path().join("nested");
    fs::rename(folder.join("value.json"), folder.join("value.bak")).unwrap();
    assert_eq!(store(&dir).load(), Loaded::Recovered(vec![7]));
}

#[test]
fn damage_without_a_backup_is_reported_as_lost() {
    let dir = TempDir::new().unwrap();
    store(&dir).save(&vec![1]).unwrap();
    fs::write(dir.path().join("nested/value.json"), "garbage").unwrap();
    assert_eq!(store(&dir).load(), Loaded::Lost);
}

#[test]
fn the_app_starts_with_a_notice_when_the_shelf_is_damaged() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("shelf.json"), "garbage").unwrap();
    fs::write(dir.path().join("settings.json"), "garbage").unwrap();
    let state = AppState::load(dir.path());
    assert!(state.startup_notice().is_some());
    assert!(state.view().items.is_empty());
    assert_eq!(state.settings(), AppSettings::default());
}

#[test]
fn settings_survive_a_restart() {
    let dir = TempDir::new().unwrap();
    let state = AppState::load(dir.path());
    let changed = state.change_settings(|s| {
        s.theme = Theme::Dark;
        s.always_on_top = false;
        s.window_x = Some(-1200);
        s.window_y = Some(40);
    });
    state.save_settings().unwrap();
    assert_eq!(AppState::load(dir.path()).settings(), changed);
}

#[test]
fn settings_accept_missing_fields_and_repair_bad_sizes() {
    let settings: AppSettings =
        serde_json::from_str(r#"{"window_width":-5,"window_height":1e9,"future":true}"#).unwrap();
    let settings = settings.sanitized();
    assert!((settings.window_width - AppSettings::MIN_WIDTH).abs() < f64::EPSILON);
    assert!((settings.window_height - 4000.0).abs() < f64::EPSILON);
    assert!(settings.always_on_top);
}

#[test]
fn every_theme_has_a_stable_name() {
    for (theme, name) in [
        (Theme::Glass, "glass"),
        (Theme::System, "system"),
        (Theme::Light, "light"),
        (Theme::Dark, "dark"),
    ] {
        assert_eq!(serde_json::to_value(theme).unwrap(), name);
    }
}

#[test]
fn invalid_settings_are_rejected() {
    assert!(serde_json::from_str::<AppSettings>(r#"{"theme":"neon"}"#).is_err());
}
