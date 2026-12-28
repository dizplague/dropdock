//! Local JSON storage with atomic writes and recovery.

mod settings;
mod store;

pub use settings::{AppSettings, Theme};
pub use store::{JsonStore, Loaded};
