# DropDock architecture

Companion to [PRD.md](PRD.md). It records how the requirements were read, what was chosen, and why.

## 1. Requirements summary

**Purpose.** A floating shelf that holds *references* to files, so people can collect from several folders and drag them all somewhere else later.

**Users.** Designers, office workers, students, content creators, developers and gamers on Windows 10/11 x64.

**Core flow.** Drop or pick files → collect more from other folders → drag one, several or all out → references stay for reuse.

| ID | Feature | Release |
|---|---|---|
| F01 | Floating shelf, compact and expanded views | 0.1.0 |
| F02 | Add by drop or native picker | 0.1.0 |
| F03 | Drag out, copy only | 0.1.0 |
| F04 | Previews: name, type, size, thumbnail | 0.1.0 |
| F05 | Select, remove, clear, show in Explorer | 0.1.0 |
| F06 | System tray | 0.1.0 |
| F07 | Persistence and unavailable files | 0.1.0 |
| F08–F10 | Global shortcut, named collections, auto-activation | Later (PRD §7) |

### Gaps in the PRD and how they were resolved

| Gap | Decision |
|---|---|
| `AppSettings` has no window size, but F07 requires remembering it | Added `window_width` and `window_height` |
| Folders are not mentioned, but Explorer drags can contain them | Accepted as references; no size shown |
| No schema version on the JSON files | Added a `version` field to both files |
| Relaunching while hidden in the tray is undefined | Single instance; a relaunch shows the shelf |
| Some selected files missing when a drag starts | Drag the available ones and say how many were skipped |
| Saved position may be on a monitor that is gone | Fall back to the primary monitor's bottom-right corner |
| Online-only OneDrive files | Never read for thumbnails, because that would trigger a download |

### Risks

| Risk | Mitigation |
|---|---|
| Native drag-out (the PRD's main risk) | `drag` crate over OLE `DoDragDrop`; a Windows CI test checks the shell data object for files from different folders. **Still needs the manual tests in [TESTING.md](TESTING.md).** |
| WebView2 pushes idle memory over 100 MB | Small frontend and lazy, size-capped thumbnails. **Must be measured on Windows.** |
| Unsigned installer triggers SmartScreen | Documented; code signing is a release decision |
| Dragging into an app running as administrator | Windows blocks this (UIPI); documented limitation |

## 2. Technology decisions

| Area | Chosen | Alternatives and reason |
|---|---|---|
| Shell | **Tauri 2** (stable) | Tauri 3 is alpha. Electron would miss the size and memory targets. |
| Frontend | **Svelte 5 + TypeScript** | React was an option "if needed". The PRD names Svelte, and it ships a smaller runtime for a single small window. |
| Storage | **Versioned JSON** | SQLite was an option "if required". The data is one short ordered list and one settings record, always read and written whole. PRD §9 also asks for no database without a clear need. |
| Drag-out | **`drag` 2.x** | Hand-written OLE would add a lot of `unsafe`. The crate offers the destination only `DROPEFFECT_COPY`, so a drop can never move the original. |
| Installer | **NSIS, per user** | Produces an `.exe`, needs no admin rights, creates the Start menu shortcut. |

Application code contains no `unsafe`; the crate denies it by lint, and only the Windows shell test opts out.

## 3. Structure

```text
src/                     Svelte interface; no file paths are ever sent to Rust
├── components/          Shelf, CompactShelf, FileItem, Settings
├── stores/              Reactive state fed by Rust events
└── lib/                 IPC wrapper, selection, drag gesture, formatting
src-tauri/src/
├── shelf/               Domain: items, duplicate rule, ordering. No I/O, no Tauri
├── filesystem/          Metadata, availability, thumbnails
├── persistence/         Versioned atomic JSON, settings
├── platform/            Window placement, tray, outgoing drag
├── commands/            Thin IPC layer
├── state.rs             Shared state and use cases
├── error.rs             Typed errors with user-facing messages
└── lib.rs               Wiring
```

`platform/` is the PRD's proposed `windows/` module, renamed to avoid confusion with the `windows` crate.

Dependencies point inwards: `commands` and `platform` → `state` → `shelf`, `filesystem`, `persistence`. Only the outer modules know about Tauri, so the rules can be tested without a window.

### Reasoning chain

```text
Domain:   originals must never change; the UI must not block; state survives a crash
   ↓
Design:   Shelf is an aggregate with private items; one writer; revisioned snapshots
   ↓
Language: Mutex held only for memory + the save, never across file inspection or await;
          blocking work on the blocking pool; a semaphore bounds image decoding
```

## 4. Data design

Location: `%LOCALAPPDATA%\io.github.dropdock\`. Local rather than roaming, because absolute paths only make sense on one machine.

`shelf.json`

```json
{
  "version": 1,
  "data": [
    {
      "id": "0b0e…",
      "path": "C:\\Work\\logo.png",
      "name": "logo.png",
      "extension": "png",
      "size_bytes": 20480,
      "is_dir": false,
      "added_at": 1767225600
    }
  ]
}
```

`settings.json` uses the same envelope around `always_on_top`, `theme`, `compact_mode`, `window_x`, `window_y`, `window_width`, `window_height` and `tray_hint_shown`. Unknown or missing fields fall back to defaults.

`thumbnails/` holds PNG files named by a hash of path, size and modification time, so an edited image gets a new entry. At startup the cache is trimmed to 50 MB, oldest first, and can be cleared from Settings.

**Invariants**

- Paths are absolute, valid Unicode and unique (case-insensitive on Windows).
- Item order is insertion order.
- `available` is never stored; it is checked whenever a snapshot is built.

**Write protocol.** Write `*.tmp`, flush to disk, keep the old file as `*.bak`, rename into place. On load, a missing or damaged file falls back to `*.bak`; a damaged file is kept as `*.corrupt` and the user is told.

## 5. Runtime behaviour

- **Incoming files** arrive in Rust from the window's native drop event or the native picker. The frontend never supplies a path, only item IDs, which removes a whole class of path validation bugs.
- **State changes** publish a full snapshot with a revision number. The frontend ignores older revisions, so overlapping updates cannot show stale data.
- **Outgoing drag** starts from a pointer gesture, not HTML5 drag, which Tauri disables on Windows when native drops are on. `DoDragDrop` runs on the main thread, as OLE requires. Drops back onto the shelf during an outgoing drag are ignored.
- **Availability** is refreshed when the window gains focus or the pointer enters it. There is no polling or file watcher, so an idle shelf uses no CPU.
- **Closing** hides to the tray. Only Exit ends the process.

- **Glass theme.** The window is always transparent; opaque themes simply paint over it. Glass adds Windows acrylic behind a CSS tint and gloss. Windows drops the blur for inactive windows, so the look and the text contrast do not depend on it.

## 6. Security

- Strict CSP with no remote content, and no network code.
- Each command is individually allowed in `capabilities/main.json`.
- Files are never opened or executed. "Show in folder" only selects them in Explorer.
- Image decoding has pixel, memory and file size limits, and a decoder panic is contained.
- Panics unwind rather than abort for that reason.
