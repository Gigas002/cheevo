use std::io;
use std::path::PathBuf;

/// Why achievements couldn't be unlocked through the Steam client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// No Steam installation has the library.
    #[error("no linux64/steamclient.so in {}; set steam_dir to where Steam is installed", list(.0))]
    NoLibrary(Vec<PathBuf>),
    /// The library, or a function in it, can't be loaded.
    #[error("cannot load {}: {reason}", path.display())]
    Load {
        /// The library.
        path: PathBuf,
        /// What the loader said.
        reason: String,
    },
    /// The library hasn't got an interface cheevo needs.
    #[error("this Steam client has no {0}")]
    NoInterface(&'static str),
    /// No Steam client to talk to.
    #[error("the Steam client isn't running")]
    NotRunning,
    /// The client is in offline mode, or still signing in.
    #[error("the Steam client is offline")]
    Offline,
    /// The client is signed in to another account.
    #[error(
        "the Steam client is signed in to another account than cheevo ({client}, not {expected})"
    )]
    OtherAccount {
        /// The client's Steam ID.
        client: u64,
        /// cheevo's.
        expected: u64,
    },
    /// Steam didn't answer.
    #[error("the Steam client didn't answer {0}")]
    Timeout(&'static str),
    /// Steam answered with a failure.
    #[error("Steam refused {what} (result {result})")]
    Refused {
        /// What was asked.
        what: &'static str,
        /// Steam's result code.
        result: i32,
    },
    /// The client doesn't take an achievement.
    #[error("the Steam client doesn't accept achievement {0}")]
    Achievement(String),
    /// The child process couldn't be run.
    #[error("cannot run the unlocking process: {0}")]
    Spawn(#[from] io::Error),
    /// The child process failed; the text is what it said.
    #[error("{0}")]
    Worker(String),
}

fn list(paths: &[PathBuf]) -> String {
    let paths: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    paths.join(", ")
}
