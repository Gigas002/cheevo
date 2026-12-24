//! `cheevo`: the command line. Parses it, resolves the settings, and runs [`app::run`] on
//! stdout; everything else is in modules.

mod app;
mod cli;
mod error;
mod logger;
mod terminal;

use std::process::ExitCode;

use cheevo_config::Settings;
use cheevo_steam::{Network, Paths};
use clap::Parser;

use cli::Cli;
use error::Error;

fn main() -> ExitCode {
    if let Some(code) = cheevo_steam::run_if_worker() {
        return code;
    }
    let cli = Cli::parse();
    logger::init(cli.verbose);
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            e.exit_code().into()
        }
    }
}

fn run(cli: Cli) -> Result<(), Error> {
    let default = cheevo_config::default_path().filter(|_| !cli.no_config);
    let file = cheevo_config::load(cli.config.as_deref(), default.as_deref())?;
    let settings = Settings::resolve(cli.overrides(), file);
    let paths = Paths::of_user().ok_or(Error::NoHome)?;
    let mut steam = Network::new(paths, settings)?;
    app::run(
        &cli.command,
        &mut steam,
        &mut terminal::Tty,
        &mut std::io::stdout().lock(),
    )
}
