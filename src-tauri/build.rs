/// Every command listed here must also be allowed in `capabilities/main.json`.
const COMMANDS: &[&str] = &[
    "initial_state",
    "refresh_shelf",
    "pick_files",
    "remove_items",
    "clear_shelf",
    "reveal_item",
    "start_drag",
    "thumbnail",
    "update_settings",
    "clear_thumbnails",
    "hide_shelf",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("tauri.conf.json and capabilities should be valid");
}
