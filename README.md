# DropDock

A lightweight, open-source floating file shelf for Windows, built with Rust and Tauri. Collect files from multiple folders and drag them wherever you need them.

- **Collect**: drop files on the shelf from any folder, or use the file picker.
- **Reuse**: drag one, several or all of them into Explorer, a browser, an email or another app. They stay on the shelf.
- **Safe**: DropDock stores references. It never moves, changes, opens or deletes your files.
- **Private**: no accounts, no telemetry, no network code.

## Install

Requires 64-bit Windows 10 or 11. Download the installer from the Releases page; it needs no administrator rights. A portable `.exe` is also provided.

- The installer is not code-signed yet, so SmartScreen may warn you. Compare the file with `SHA256SUMS.txt` before running it.
- DropDock uses Microsoft's WebView2 runtime, which Windows 11 and most Windows 10 PCs already have. If it is missing, the installer downloads it. The portable version needs it installed already.

## Use

| Action | How |
|---|---|
| Select several files | Ctrl+click, Shift+click or Ctrl+A |
| Copy files elsewhere | Drag the selection out |
| Copy everything | Switch to the compact view and drag the stack |
| Move through the list | Arrow keys, Home, End; Space toggles, Shift extends |
| Show a file in Explorer | Folder button or Enter |
| Remove from the shelf | × button on the row, or Delete. On a selected file it removes the whole selection |
| Hide or show the shelf | Close button, tray icon |
| Quit | Tray menu → Exit DropDock |

Windows does not allow dragging from DropDock into an app that is running as administrator.

Your shelf and settings are stored in `%LOCALAPPDATA%\io.github.dropdock`.

Choose a theme in Settings: Glass (the default), System, Light or Dark. Glass uses the Windows blur effect, which Windows shows as a solid colour while the shelf is inactive, or always if transparency effects are turned off.

## Develop

You need [Node.js](https://nodejs.org) 24, [Rust](https://rustup.rs) 1.90 or later, and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev     # run
npm run tauri build   # installer in src-tauri/target/release/bundle/nsis
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the design.

## License

[MIT](LICENSE)
