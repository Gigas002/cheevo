//! The command line's errors and their exit codes.

use std::io;

use cheevo_config::ConfigError;

/// What can go wrong.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A use case failed.
    #[error(transparent)]
    App(#[from] cheevo_app::Error),
    /// The config file can't be used.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// There is no home directory to keep the login under.
    #[error("no home directory: set HOME")]
    NoHome,
    /// A question can't be asked.
    #[error("{0} needs a terminal{1}")]
    NoTerminal(&'static str, &'static str),
    /// Steam didn't take some achievements.
    #[error("Steam didn't unlock {}", .0.join(", "))]
    Refused(Vec<String>),
    /// Input or output failed.
    #[error("{0}")]
    Io(#[from] io::Error),
}

impl Error {
    /// The exit code: 2 for bad usage or a bad config, 1 for a failure.
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Config(_) | Self::NoTerminal(..) => 2,
            _ => 1,
        }
    }
}
