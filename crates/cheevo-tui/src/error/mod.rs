//! The frontend's errors and their exit codes.

use std::io;
use std::path::PathBuf;

use cheevo_config::ConfigError;

#[cfg(test)]
mod tests;

/// What can go wrong around the screen; what goes wrong with Steam is shown on it.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Standard input or output isn't a terminal.
    #[error("cheevo-tui needs a terminal")]
    NoTerminal,
    /// The config file can't be used.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The log file can't be created.
    #[error("cannot write the log {}: {source}", path.display())]
    Log {
        /// The file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// There is no home directory to keep the login under.
    #[error("no home directory: set HOME")]
    NoHome,
    /// The terminal failed.
    #[error("the terminal failed: {0}")]
    Terminal(#[from] io::Error),
}

impl Error {
    /// The exit code: 2 for bad usage or a bad config, 1 for a failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::NoTerminal | Self::Config(_) => 2,
            Self::Log { .. } | Self::NoHome | Self::Terminal(_) => 1,
        }
    }
}
