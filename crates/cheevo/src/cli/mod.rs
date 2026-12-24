//! The arguments.

use std::path::PathBuf;

use cheevo_config::{Overrides, UnlockVia};
use clap::{Parser, Subcommand};

#[cfg(test)]
mod tests;

/// Unlock Steam achievements.
#[derive(Debug, Parser)]
#[command(name = "cheevo", version, arg_required_else_help = true)]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,

    /// Config file to read instead of ~/.config/cheevo/config.toml
    #[arg(long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Read no config file
    #[arg(long, global = true, conflicts_with = "config")]
    pub no_config: bool,

    /// How to send unlocking: network (cheevo's own connection) or steamclient (the running
    /// Steam client)
    #[arg(long, global = true, value_name = "HOW")]
    pub via: Option<UnlockVia>,

    /// Where Steam is installed, for --via steamclient
    #[arg(long, global = true, value_name = "DIR")]
    pub steam_dir: Option<PathBuf>,

    /// Say on stderr what is being done
    #[arg(long, short, global = true)]
    pub verbose: bool,
}

/// The subcommands.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// Sign in to Steam, by scanning a QR code with the Steam app or with a password
    Login {
        /// Sign in with this account's password instead of a QR code
        #[arg(long, value_name = "ACCOUNT")]
        user: Option<String>,
    },
    /// Sign out: revoke cheevo's token at Steam and forget it
    Logout,
    /// List the games that have achievements or stats, with their app IDs
    Games {
        /// Only games whose name has all these words, or with this app ID
        query: Vec<String>,
    },
    /// List a game's achievements
    Achievements {
        /// The game's app ID
        app_id: u32,
        /// Only those still locked
        #[arg(long)]
        locked: bool,
    },
    /// Unlock achievements of a game
    Unlock {
        /// The game's app ID
        app_id: u32,
        /// The achievements, by the API name `cheevo achievements` lists
        #[arg(required_unless_present = "all", conflicts_with = "all")]
        names: Vec<String>,
        /// Every achievement that can be unlocked
        #[arg(long)]
        all: bool,
        /// Don't ask before unlocking
        #[arg(long, short)]
        yes: bool,
    },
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
