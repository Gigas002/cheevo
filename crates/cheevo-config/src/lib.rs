//! cheevo's settings, resolved the same way by every frontend: a flag, else the config file's
//! key, else the default (docs/ARCHITECTURE.md §3).

pub mod config;
pub mod settings;

pub use config::{ConfigError, FileConfig, default_path, load};
pub use settings::{Overrides, Settings, UnlockVia};
