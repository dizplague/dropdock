use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Translucent and glossy, in light or dark to match Windows.
    #[default]
    Glass,
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub always_on_top: bool,
    pub theme: Theme,
    pub compact_mode: bool,
    /// Physical pixels. `None` until the window has been placed once.
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
    /// Logical pixels of the expanded view.
    pub window_width: f64,
    pub window_height: f64,
    /// Whether the "still running in the tray" notification was shown.
    pub tray_hint_shown: bool,
}

impl AppSettings {
    pub const MIN_WIDTH: f64 = 260.0;
    pub const MIN_HEIGHT: f64 = 260.0;
    const MAX_SIDE: f64 = 4000.0;

    /// Brings hand-edited or damaged values back into a usable range.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        let defaults = Self::default();
        self.window_width = clamp(self.window_width, Self::MIN_WIDTH, defaults.window_width);
        self.window_height = clamp(self.window_height, Self::MIN_HEIGHT, defaults.window_height);
        self
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            theme: Theme::Glass,
            compact_mode: false,
            window_x: None,
            window_y: None,
            window_width: 320.0,
            window_height: 420.0,
            tray_hint_shown: false,
        }
    }
}

fn clamp(value: f64, min: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, AppSettings::MAX_SIDE)
    } else {
        fallback
    }
}
