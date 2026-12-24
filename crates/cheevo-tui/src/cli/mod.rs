//! The arguments.

use std::path::PathBuf;

use cheevo_config::{Overrides, UnlockVia};
use clap::Parser;

/// Unlock Steam achievements in a terminal UI.
#[derive(Debug, Parser)]
#[command(name = "cheevo-tui", version)]
pub struct Cli {
    /// Try it with made-up games: no sign-in, and nothing is read from or sent to Steam
    #[arg(long)]
    pub demo: bool,

    /// Config file to read instead of ~/.config/cheevo/config.toml
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Read no config file
    #[arg(long, conflicts_with = "config")]
    pub no_config: bool,

    /// How to send unlocking: network (cheevo's own connection) or steamclient (the running
    /// Steam client)
    #[arg(long, value_name = "HOW")]
    pub via: Option<UnlockVia>,

    /// Where Steam is installed, for --via steamclient
    #[arg(long, value_name = "DIR")]
    pub steam_dir: Option<PathBuf>,

    /// Write a log to this file
    #[arg(long, value_name = "FILE")]
    pub log_file: Option<PathBuf>,
}

impl Cli {
    /// The settings the flags set.
    pub fn overrides(&self) -> Overrides {
        Overrides {
            unlock_via: self.via,
            steam_dir: self.steam_dir.clone(),
        }
    }
}
