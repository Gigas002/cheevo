//! The application: checks for a terminal, resolves the settings, starts Steam on its worker,
//! runs the screens in the [`ui`] loop until the user quits, and restores the terminal.

use std::io::{self, IsTerminal};

use cheevo_app::worker::Worker;
use cheevo_app::{Demo, Steam, SystemClock};
use cheevo_config::Settings;
use cheevo_steam::{Network, Paths};

use crate::cli::Cli;
use crate::error::Error;
use crate::logger;
use crate::screens::Screens;
use crate::ui::{self, input};

/// Runs until the user quits.
///
/// # Errors
///
/// [`Error`]: everything but [`Error::Terminal`] before anything is drawn.
pub fn run(cli: &Cli) -> Result<(), Error> {
    if !(io::stdin().is_terminal() && io::stdout().is_terminal()) {
        return Err(Error::NoTerminal);
    }
    let default = cheevo_config::default_path().filter(|_| !cli.no_config);
    let file = cheevo_config::load(cli.config.as_deref(), default.as_deref())?;
    let settings = Settings::resolve(cli.overrides(), file);
    logger::init(cli.log_file.as_deref())?;
    let steam: Box<dyn Steam> = if cli.demo {
        Box::new(Demo::default())
    } else {
        let paths = Paths::of_user().ok_or(Error::NoHome)?;
        Box::new(Network::new(paths, settings.clone())?)
    };
    let signed_in = steam.account().is_some();
    let worker = Worker::start(steam);

    let mut screens = Screens::new(Box::new(worker), signed_in, settings.unlock_via);
    if cli.demo {
        screens = screens.demo();
    }
    let mut terminal = ratatui::init();
    let clock = SystemClock::start();
    let result = ui::run(&mut screens, &mut input::Terminal, &clock, &mut |s| {
        terminal.draw(|frame| s.draw(frame)).map(|_| ())
    });
    ratatui::restore();
    Ok(result?)
}
