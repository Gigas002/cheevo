//! The application: runs one command over the [`Steam`] port and writes its result to the
//! `Write` it is given, so tests need neither Steam nor a process.

use std::io::{self, Write};

use cheevo_app::{Password, QrEvent, Steam, library, qr, unlock};
use cheevo_core::{Achievement, Selection, plan, printable, search};

use crate::cli::Command;
use crate::error::Error;
use crate::terminal::Ask;

#[cfg(test)]
mod tests;

/// Runs `command`. A closed output (`cheevo games | head`) isn't an error.
///
/// # Errors
///
/// [`Error`]: the use case's, or that a question needs a terminal.
pub fn run(
    command: &Command,
    steam: &mut dyn Steam,
    ask: &mut dyn Ask,
    out: &mut impl Write,
) -> Result<(), Error> {
    let result = match command {
        Command::Login { user } => login(user.as_deref(), steam, ask, out),
        Command::Logout => logout(steam, out),
        Command::Games { query } => games(&query.join(" "), steam, out),
        Command::Achievements { app_id, locked } => achievements(*app_id, *locked, steam, out),
        Command::Unlock {
            app_id,
            names,
            all,
            yes,
        } => {
            let selection = if *all {
                Selection::All
            } else {
                Selection::Named(names.clone())
            };
            unlock_selection(*app_id, &selection, *yes, steam, ask, out)
        }
    };
    match result {
        Err(Error::Io(e)) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn login(
    user: Option<&str>,
    steam: &mut dyn Steam,
    ask: &mut dyn Ask,
    out: &mut impl Write,
) -> Result<(), Error> {
    let account = if let Some(user) = user {
        if !ask.interactive() {
            return Err(Error::NoTerminal("signing in with a password", ""));
        }
        steam.login(Password {
            account: user.to_owned(),
            password: ask.password(&format!("Password for {user}: "))?,
        })?
    } else {
        eprintln!("Connecting to Steam...");
        let mut written = Ok(());
        let account = steam.login_qr(&mut |event| {
            if written.is_ok() {
                written = show_qr(&event, out);
            }
        })?;
        written?;
        account
    };
    writeln!(out, "Signed in as {}", printable(&account))?;
    Ok(())
}

fn show_qr(event: &QrEvent, out: &mut impl Write) -> io::Result<()> {
    match event {
        QrEvent::Code(address) => {
            writeln!(out, "Scan this with the Steam app on your phone:")?;
            for line in qr::lines(address).unwrap_or_default() {
                // Black on white, whatever the terminal's colours are.
                writeln!(out, "\x1b[30;107m{line}\x1b[0m")?;
            }
            writeln!(out, "{}", printable(address))?;
        }
        QrEvent::Scanned => writeln!(out, "Scanned; approve it in the Steam app")?,
    }
    out.flush()
}

fn logout(steam: &mut dyn Steam, out: &mut impl Write) -> Result<(), Error> {
    let Some(account) = steam.account() else {
        writeln!(out, "Not signed in")?;
        return Ok(());
    };
    let failure = steam.logout()?;
    writeln!(out, "Signed out {}", printable(&account))?;
    if let Some(reason) = failure {
        eprintln!(
            "warning: Steam didn't revoke the token ({reason}); you can remove the device \
             \"cheevo\" in the Steam app under Steam Guard"
        );
    }
    Ok(())
}

fn games(query: &str, steam: &mut dyn Steam, out: &mut impl Write) -> Result<(), Error> {
    for game in search(&library(steam)?, query) {
        writeln!(out, "{:>8}  {}", game.app_id, game.name)?;
    }
    Ok(out.flush()?)
}

fn achievements(
    app_id: u32,
    locked: bool,
    steam: &mut dyn Steam,
    out: &mut impl Write,
) -> Result<(), Error> {
    let all = steam.achievements(app_id)?;
    let width = all
        .iter()
        .map(|a| a.api_name.chars().count())
        .max()
        .unwrap_or(0);
    for a in all.iter().filter(|a| !locked || a.unlocked.is_none()) {
        writeln!(out, "{}", line(a, width))?;
    }
    let done = all.iter().filter(|a| a.unlocked.is_some()).count();
    writeln!(out, "{done} of {} unlocked", all.len())?;
    Ok(out.flush()?)
}

/// `[x] ACH_WIN   12.5%  Winner: Win once (2023-11-14)`
fn line(a: &Achievement, width: usize) -> String {
    let state = if a.unlocked.is_some() {
        "[x]"
    } else if a.protected {
        "[!]"
    } else {
        "[ ]"
    };
    let percent = a
        .global_percent
        .map_or_else(|| "     -".to_owned(), |p| format!("{p:>5.1}%"));
    let mut line = format!(
        "{state} {:<width$}  {percent}  {}",
        printable(&a.api_name),
        a.name
    );
    if !a.description.is_empty() {
        line += &format!(": {}", a.description);
    }
    if let Some(date) = a.unlocked.and_then(|unlock| unlock.date()) {
        line += &format!(" ({date})");
    }
    line
}

fn unlock_selection(
    app_id: u32,
    selection: &Selection,
    yes: bool,
    steam: &mut dyn Steam,
    ask: &mut dyn Ask,
    out: &mut impl Write,
) -> Result<(), Error> {
    if !yes {
        if !ask.interactive() {
            return Err(Error::NoTerminal("asking before unlocking", "; pass --yes"));
        }
        let plan =
            plan(&steam.achievements(app_id)?, selection).map_err(cheevo_app::Error::from)?;
        if !plan.unlock.is_empty() {
            let names = printable(&plan.unlock.join(", "));
            let question = format!("Unlock {} in {app_id}: {names}?", plan.unlock.len());
            if !ask.confirm(&question)? {
                writeln!(out, "Nothing unlocked")?;
                return Ok(());
            }
        }
    }
    let outcome = unlock(steam, app_id, selection)?;
    for name in &outcome.already {
        writeln!(out, "already unlocked  {}", printable(name))?;
    }
    for name in &outcome.unlocked {
        writeln!(out, "unlocked          {}", printable(name))?;
    }
    if outcome.already.is_empty() && outcome.unlocked.is_empty() && outcome.refused.is_empty() {
        writeln!(out, "Nothing to unlock")?;
    }
    out.flush()?;
    if outcome.refused.is_empty() {
        Ok(())
    } else {
        Err(Error::Refused(outcome.refused))
    }
}
