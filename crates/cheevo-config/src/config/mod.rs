//! The config file, `$XDG_CONFIG_HOME/cheevo/config.toml`, shared by every frontend. It is
//! only read here; [`crate::settings`] merges it with the flags and defaults.

use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::UnlockVia;

#[cfg(test)]
mod tests;

/// The config file's keys, all optional.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// How unlocking is sent.
    pub unlock_via: Option<UnlockVia>,
    /// Where Steam is installed, for `unlock_via = "steamclient"`.
    pub steam_dir: Option<PathBuf>,
}

/// A config file that can't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// It can't be read.
    #[error("cannot read {}: {source}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// It isn't valid.
    #[error("{}: {source}", path.display())]
    Parse {
        /// The file.
        path: PathBuf,
        /// Why, with the line.
        source: Box<toml::de::Error>,
    },
}

/// The default config file, where the platform keeps them; `None` without a home directory.
pub fn default_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("cheevo/config.toml"))
}

/// Reads the config file the user named, which must exist, or else `default`, which may not.
///
/// # Errors
///
/// [`ConfigError`], naming the file.
pub fn load(named: Option<&Path>, default: Option<&Path>) -> Result<FileConfig, ConfigError> {
    let Some(path) = named.or(default) else {
        return Ok(FileConfig::default());
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if named.is_none() && e.kind() == io::ErrorKind::NotFound => {
            return Ok(FileConfig::default());
        }
        Err(source) => {
            return Err(ConfigError::Read {
                path: path.into(),
                source,
            });
        }
    };
    toml::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.into(),
        source: Box::new(source),
    })
}
