//! The logs, on stderr: warnings, or everything cheevo and its Steam crates say.

use tracing_subscriber::EnvFilter;

/// Installs the logger; `verbose` is `--verbose`.
pub fn init(verbose: bool) {
    let filter = if verbose {
        "info,cheevo_app=debug,cheevo_steam=debug,gaki_steam_session=debug,gaki_steam_stats=debug"
    } else {
        "warn"
    };
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(filter))
        .with_writer(std::io::stderr)
        .without_time()
        .init();
}
