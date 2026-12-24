//! `cheevo-tui`: cheevo in a terminal. Parses the arguments, hands over to [`app::run`] and
//! turns the outcome into an exit code; everything else is in modules.

mod app;
mod cli;
mod error;
mod logger;
mod screens;
#[cfg(test)]
mod testing;
mod ui;
mod widgets;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    if let Some(code) = cheevo_steam::run_if_worker() {
        return code;
    }
    match app::run(&cli::Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            e.exit_code().into()
        }
    }
}
