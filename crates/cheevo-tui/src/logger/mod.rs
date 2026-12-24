//! The log: to a file when asked for, never to the screen.

use std::fs::File;
use std::path::Path;
use std::sync::Mutex;

use tracing_subscriber::EnvFilter;

use crate::error::Error;

const FILTER: &str =
    "info,cheevo_app=debug,cheevo_steam=debug,gaki_steam_session=debug,gaki_steam_stats=debug";

/// Logs to `file`, if one is given.
///
/// # Errors
///
/// [`Error::Log`] when it can't be created.
pub fn init(file: Option<&Path>) -> Result<(), Error> {
    let Some(path) = file else {
        return Ok(());
    };
    let file = File::create(path).map_err(|source| Error::Log {
        path: path.into(),
        source,
    })?;
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(FILTER))
        .with_writer(Mutex::new(file))
        .with_ansi(false)
        .init();
    Ok(())
}
