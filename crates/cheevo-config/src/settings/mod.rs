//! The settings every frontend resolves the same way: flag, else config key, else default.

use std::path::PathBuf;
use std::str::FromStr;

use serde::Deserialize;

use crate::config::FileConfig;

#[cfg(test)]
mod tests;

/// How unlocking is sent to Steam. Reading always goes over the network.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnlockVia {
    /// Over cheevo's own connection to Steam. Needs no Steam client.
    #[default]
    Network,
    /// Through the running Steam client's `steamclient.so`, as a game does.
    SteamClient,
}

impl FromStr for UnlockVia {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        match text {
            "network" => Ok(Self::Network),
            "steamclient" => Ok(Self::SteamClient),
            _ => Err(format!("expected network or steamclient, not {text}")),
        }
    }
}

/// The resolved settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// How unlocking is sent.
    pub unlock_via: UnlockVia,
    /// Where Steam is installed; `None` looks in the usual places.
    pub steam_dir: Option<PathBuf>,
}

/// What the command line sets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overrides {
    /// `--via`.
    pub unlock_via: Option<UnlockVia>,
    /// `--steam-dir`.
    pub steam_dir: Option<PathBuf>,
}

impl Settings {
    /// Merges the command line over the config file over the defaults.
    pub fn resolve(flags: Overrides, file: FileConfig) -> Self {
        let default = Self::default();
        Self {
            unlock_via: flags
                .unlock_via
                .or(file.unlock_via)
                .unwrap_or(default.unlock_via),
            steam_dir: flags.steam_dir.or(file.steam_dir).or(default.steam_dir),
        }
    }
}
