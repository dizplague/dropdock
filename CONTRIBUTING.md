# Contributing

Thanks for helping. For anything larger than a fix, please open an issue first; [docs/PRD.md](docs/PRD.md) lists what is in and out of scope.

## Before opening a pull request

```bash
npm run check
npm test
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Changes to dragging, the window or the tray also need the relevant steps in [docs/TESTING.md](docs/TESTING.md) on a real Windows machine.

## Rules that must hold

- Never move, change, open or delete a user's original file.
- The interface sends item IDs to Rust, never paths.
- No network access and no telemetry.
- A new command goes in `lib.rs`, `build.rs` and `capabilities/main.json`.
- No `unsafe` in application code.
