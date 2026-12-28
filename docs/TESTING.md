# Manual Windows tests

Automated tests cannot perform a real drag between applications. Run this list on Windows 10 and 11 before publishing a release.

## Dragging

- [ ] Drop files from two folders onto the shelf. Both sets are listed.
- [ ] Drag one file into Explorer. It is copied, and the original remains.
- [ ] Drag files **from different folders** into Explorer together. All are copied.
- [ ] Repeat while holding Shift. The files are still copied, not moved.
- [ ] Drag several files into a browser upload area and a web email.
- [ ] Drag several files into a desktop app, such as an email client.
- [ ] Press Esc during a drag, and drop on something that refuses files. The shelf is unchanged.
- [ ] Drag a file out and back onto the shelf. Nothing is added and no message appears.
- [ ] After each drag, the shelf still reacts to the next click and drag.
- [ ] Drag selected text over the shelf. It does not highlight.
- [ ] In the compact view, drag everything out.

## Files

- [ ] Delete a file on the shelf, then point at the shelf. It is marked unavailable and can be removed.
- [ ] Clear the shelf. All originals are still there.
- [ ] Add 100 files, including large photos. The window stays responsive.
- [ ] Add an online-only OneDrive image. It is not downloaded.
- [ ] Add a file with a path over 260 characters and one on a network share, then drag both out.

## Window and tray

- [ ] The shelf stays above other windows, and stops when the setting is turned off.
- [ ] Glass theme: blur shows behind the focused shelf, and text stays readable over light and dark backgrounds, focused and unfocused. Moving the window is smooth.
- [ ] Switching between all four themes leaves no blur or black areas behind. Corners look right on Windows 10 and 11.
- [ ] Close hides to the tray, with a notification the first time only.
- [ ] All four tray menu items work. Left-clicking the icon toggles the shelf.
- [ ] Starting DropDock again shows the running shelf.
- [ ] Items, order, position, size, view and theme survive Exit and restart.
- [ ] Move the shelf to a second monitor, exit, unplug it and start. The shelf is visible.
- [ ] Repeat the layout checks at 100%, 150% and 200% scaling, and across monitors with different scaling.

## Measurements (PRD §12)

| Metric | Target | Result |
|---|---|---|
| Cold start | < 2 s | |
| Idle memory, including WebView2 processes | < 100 MB | |
| Installer size | < 20 MB | Checked in CI |
