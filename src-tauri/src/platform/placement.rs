//! Pure geometry for keeping the shelf on a visible monitor.

const MARGIN: f64 = 24.0;

/// Usable area of a monitor in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
}

/// Chooses the window's top-left corner in physical pixels.
///
/// `size` is logical. A saved position is kept, nudged fully into view if needed.
/// If its monitor is gone, the window goes to the bottom-right of the first screen.
#[must_use]
pub fn place(
    saved: Option<(i32, i32)>,
    size: (f64, f64),
    screens: &[Screen],
) -> Option<(i32, i32)> {
    if let Some(position) = saved {
        let best = screens
            .iter()
            .map(|screen| {
                (
                    overlap(position, physical(size, screen.scale), screen),
                    screen,
                )
            })
            .filter(|(area, _)| *area > 0)
            .max_by_key(|(area, _)| *area);
        if let Some((_, screen)) = best {
            return Some(clamp(position, physical(size, screen.scale), screen));
        }
    }
    let screen = screens.first()?;
    let (width, height) = physical(size, screen.scale);
    let margin = round(MARGIN * screen.scale);
    let corner = (
        screen.x + screen.width - width - margin,
        screen.y + screen.height - height - margin,
    );
    Some(clamp(corner, (width, height), screen))
}

fn physical((width, height): (f64, f64), scale: f64) -> (i32, i32) {
    (round(width * scale), round(height * scale))
}

#[allow(clippy::cast_possible_truncation)] // Window sizes are far below `i32::MAX`.
fn round(value: f64) -> i32 {
    value.round() as i32
}

fn overlap((x, y): (i32, i32), (width, height): (i32, i32), screen: &Screen) -> i64 {
    let shared = |start: i32, len: i32, other_start: i32, other_len: i32| {
        let end =
            (i64::from(start) + i64::from(len)).min(i64::from(other_start) + i64::from(other_len));
        (end - i64::from(start.max(other_start))).max(0)
    };
    shared(x, width, screen.x, screen.width) * shared(y, height, screen.y, screen.height)
}

/// Keeps the title bar reachable even if the window is larger than the screen.
fn clamp((x, y): (i32, i32), (width, height): (i32, i32), screen: &Screen) -> (i32, i32) {
    (
        x.min(screen.x + screen.width - width).max(screen.x),
        y.min(screen.y + screen.height - height).max(screen.y),
    )
}
