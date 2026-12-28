# DropDock — Product Requirements Document

**Version:** 1.0  
**Status:** Draft  
**Platform:** Windows 10 and 11 (x64)  
**Technology:** Rust + Tauri 2  
**License:** MIT  
**Project type:** Open-source desktop utility

## 1. Product overview

DropDock is a lightweight, floating file shelf that lets Windows users temporarily collect files and drag them into other applications without switching between folders.

**Product promise:** Collect files now. Drop them wherever you need them later.

## 2. The problem

Moving files between applications often means opening multiple Explorer windows or navigating back to the original folder. A designer preparing a client email might need a logo, a guideline PDF, and mockups from different folders. DropDock provides one place to gather them.

## 3. Target users

| User | Daily use case |
|---|---|
| Designers | Collect assets from multiple project folders |
| Office workers | Gather documents for emails and meetings |
| Students | Collect files for assignments |
| Content creators | Assemble images and videos for uploads |
| Developers | Move project files between folders |
| Gamers | Collect screenshots, clips, and mods for manual sharing |

## 4. Product goals

- Make collecting and transferring files faster than navigating between folders.
- Keep the shelf accessible without interrupting work.
- Run locally, without accounts, subscriptions, or telemetry.
- Keep original files untouched unless the user explicitly requests a file operation.
- Deliver a small, maintainable open-source application.

### Non-goals for the MVP

Not cloud storage, a full file manager, a clipboard history manager, or an automatic file organizer. No cross-device synchronization or plugins in the first release.

## 5. Core user experience

1. Select one or more files in Windows Explorer.
2. Drop files into the floating shelf, or use the file picker.
3. Collect more files from other folders without losing the first selection.
4. Drag files into an email, browser, application, or another folder.

## 6. Functional requirements

### F01 — Floating file shelf (P0)

- Compact desktop window, always on top by default.
- Draggable window position; compact and expanded views.
- Clear visual feedback when a file is dragged over the shelf.
- File count and empty-state message.
- Remember shelf position and display settings.

Acceptance: User can move the shelf, keep it visible above other windows, and drop files onto it.

### F02 — Add files (P0)

- Drag and drop from Windows Explorer.
- Native file picker with multiple-file selection.
- Store references to original files rather than copying contents.

Acceptance: Adding a file does not move, duplicate, modify, or delete the original.

### F03 — Drag files out (P0)

- Drag individual files or selected groups into compatible applications.
- Support Explorer, browser upload areas, email attachment areas, and desktop applications accepting Windows file drops.
- Default outgoing operation is copy, not move.
- Files remain on the shelf after a successful drop for reuse.

Acceptance: A user can drag a file into a compatible destination without deleting or moving the original.

### F04 — File previews (P0)

- Show file name, extension or type, and size.
- Thumbnail for supported image formats; generic icon for other types.
- Load image previews asynchronously.

Acceptance: Large images or videos do not block interaction.

### F05 — File selection and removal (P0)

- Select one or multiple items.
- Remove selected items or clear the shelf.
- Open a file's containing folder in Explorer.
- Removing items never deletes originals.

Acceptance: Clearing the shelf leaves original files intact.

### F06 — System tray (P0)

Tray menu: show/hide shelf, clear shelf, open settings, exit DropDock.

Closing the shelf hides it to the tray; Exit terminates the application.

### F07 — Session persistence (P0)

Remember file paths, item order, shelf position, window size, and preferences across restarts. Mark moved or deleted files unavailable and allow removal of the reference.

### F08 — Global keyboard shortcut (P1)

Configurable shortcut to show/hide the shelf. Suggested default: Ctrl + Shift + Space. Allow another shortcut if already in use.

### F09 — Named collections (P1)

Separate named shelves for client assets, email attachments, screenshots, or project files, each with its own file list.

### F10 — Automatic shelf activation (P1)

When enabled, show the shelf near the cursor when a file drag starts. Do not activate for text selection or non-file drags.

## 7. Feature priorities

| Feature | MVP | Future |
|---|:---:|:---:|
| Floating shelf | Yes | |
| Drag files in and out | Yes | |
| Multiple-file selection | Yes | |
| File picker | Yes | |
| Image thumbnails | Yes | |
| Remove and clear | Yes | |
| System tray | Yes | |
| Session persistence | Yes | |
| Light and dark themes | Yes | |
| Global shortcut | | Yes |
| Named collections | | Yes |
| Automatic activation | | Yes |
| File search | | Yes |
| Multi-monitor refinements | | Yes |

## 8. Interface design

Minimal, compact, unobtrusive interface with rounded corners, subtle shadows, neutral colors and one accent color. Clear drag-and-drop feedback, keyboard-accessible controls, high-DPI support, and no unnecessary animations.

Empty state: “Drop files here to keep them within reach.”

Unavailable state: “This file is no longer available. It may have been moved or deleted.”

## 9. Technical architecture

| Component | Technology |
|---|---|
| Core logic | Rust |
| Desktop framework | Tauri 2 |
| Frontend | Svelte + TypeScript |
| Local persistence | JSON |
| Windows integration | Rust Windows bindings |
| Build automation | GitHub Actions |
| Testing | Rust tests + frontend tests |
| Distribution | Windows .exe installer |

JSON is sufficient for the MVP. Avoid adding a database without a clear need.

### Architecture overview

Svelte interface (shelf, settings, previews) <-> Tauri command layer <-> Rust core (state, references, validation, persistence) <-> Windows APIs and local storage.

**Technical risk:** Native outgoing drag-and-drop is the most important feasibility check. Tauri file-drop events alone do not guarantee dragging files out into other Windows applications. Prototype and test on Windows before investing in the full interface.

### Proposed repository structure

```text
dropdock/
├── src/
│   ├── components/
│   │   ├── Shelf.svelte
│   │   ├── FileItem.svelte
│   │   └── Settings.svelte
│   ├── stores/
│   └── App.svelte
├── src-tauri/
│   ├── src/
│   │   ├── commands/
│   │   ├── shelf/
│   │   ├── filesystem/
│   │   ├── persistence/
│   │   ├── windows/
│   │   └── lib.rs
│   ├── tests/
│   ├── icons/
│   ├── Cargo.toml
│   └── tauri.conf.json
├── docs/
│   ├── PRD.md
│   ├── ARCHITECTURE.md
│   └── TASKS.md
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── README.md
├── CONTRIBUTING.md
├── LICENSE
└── .gitignore
```

## 10. Data model

### Shelf item

```rust
struct ShelfItem {
    id: String,
    path: PathBuf,
    name: String,
    extension: Option<String>,
    size_bytes: u64,
    added_at: u64,
}
```

### Application settings

```rust
struct AppSettings {
    always_on_top: bool,
    theme: Theme,
    window_x: i32,
    window_y: i32,
    compact_mode: bool,
}
```

### Data storage

Use the Windows application data directory provided by Tauri.

```text
DropDock/
├── settings.json
├── shelf.json
└── thumbnails/
```

Store file references, not copies of user files. Thumbnail caching must have a size limit and be clearable.

## 11. File handling rules

| Situation | Expected behavior |
|---|---|
| Same file added twice | Keep one reference |
| Original file deleted | Mark unavailable |
| Original file moved | Mark unavailable; allow relinking later |
| File removed from shelf | Remove reference only |
| Shelf cleared | Remove all references only |
| Unsupported file type | Show generic icon |
| Destination rejects drop | Keep shelf unchanged |
| Application crashes | Recover last saved shelf state where possible |

## 12. Non-functional requirements

Initial engineering targets, to be measured on a typical Windows laptop:

| Metric | Target |
|---|---|
| Cold startup | Under 2 seconds |
| Idle memory | Under 100 MB |
| Installer size | Under 20 MB, excluding any required WebView2 runtime |
| Offline operation | Full core functionality |
| File collection | 100 files without noticeable UI freezing |
| Privacy | No telemetry or accounts |
| Reliability | No modification of original files during normal use |

If Tauri's WebView2 dependency makes the memory or installer target impractical, document measurements before changing the architecture.

## 13. Security and privacy

- Never execute files added to the shelf.
- Never delete original files.
- Validate file paths received from the frontend.
- Restrict Tauri commands to needed functionality.
- Avoid loading remote web content.
- Generate previews only for supported image formats.
- Handle missing files and permission errors gracefully.
- Do not send file names or contents to external services.

## 14. Development roadmap

### Milestone 1 — Technical prototype

- Create Rust and Tauri project.
- Test incoming and outgoing native file drops.
- Verify multi-file dragging into Explorer and a browser.
- Confirm approach on Windows.

Done when files can be collected and dragged back out successfully.

### Milestone 2 — Core shelf

- Implement shelf state.
- Add file selection and duplicate detection.
- Build floating window.
- Add remove and clear actions.

Done when core collection works without modifying originals.

### Milestone 3 — Interface

- Build compact and expanded views.
- Add thumbnails and file icons.
- Implement light and dark themes.
- Handle empty and unavailable states.

Done when shelf is usable with mouse and keyboard.

### Milestone 4 — Windows integration

- Add system tray.
- Persist shelf contents and settings.
- Restore window position.
- Test multiple monitors and display scaling.

Done when app behaves reliably across restarts and supported Windows versions.

### Milestone 5 — Open-source release

- Add automated tests.
- Configure Windows GitHub Actions builds.
- Generate an installer.
- Write README and contribution guidelines.
- Publish version 0.1.0.

## 15. Testing strategy

### Automated tests

- Add and remove file references.
- Prevent duplicate entries.
- Save and restore shelf state.
- Handle missing files.
- Validate settings.
- Handle invalid or corrupted saved state.

### Manual Windows tests

- Drag from Explorer into DropDock.
- Drag from DropDock into Explorer.
- Attach files to a browser-based email.
- Drag multiple files into a supported application.
- Test multiple monitors and 100%, 150%, and 200% display scaling.
- Test tray behavior and application restart.
- Confirm original files remain untouched.

## 16. GitHub release strategy

**Repository name:** `dropdock`

**Description:** A lightweight, open-source floating file shelf for Windows, built with Rust and Tauri. Collect files from multiple folders and drag them wherever you need them.

### Suggested GitHub topics

`rust` · `tauri` · `windows` · `desktop-app` · `file-management` · `drag-and-drop` · `productivity` · `open-source`

### Release deliverables

- Windows x64 installer.
- Portable build if practical.
- Source code.
- Screenshots and short demo GIF.
- Installation and development instructions.
- MIT license.
- Contribution guidelines.
- GitHub issue templates.

## 17. Future roadmap

- Global shortcut to summon the shelf.
- Multiple named shelves.
- Automatic appearance during file dragging.
- File search and filtering.
- Screenshot collection.
- Optional clipboard integration.
- Linux and macOS support if there is community demand.

## 18. Definition of done — v0.1.0

DropDock is ready for its first public release when a Windows user can install it without development tools, collect files from several folders, drag them into another application, and reopen the shelf after restarting.

The release must pass automated tests and manual Windows drag-and-drop testing.
