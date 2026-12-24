//! The child process: the calling program, started again for one app.
//!
//! It is told the app on its command line, and the library, the account and the achievements
//! on its standard input, one per line; it answers on its standard output with one line,
//! `ok` or `error: <why>`. Valve's library prints there too, so the line has a mark.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use crate::{Error, sdk};

#[cfg(test)]
mod tests;

/// The hidden first argument.
const ARGUMENT: &str = "--steamclient-worker";
/// How long the child process may take. Its own waits end sooner; this is for a call into
/// Valve's library that never returns.
const LIMIT: Duration = Duration::from_secs(60);
/// Starts the answer's line.
const MARK: &str = "cheevo-steamclient: ";

/// Runs the child process's part and returns its exit code, if this process is one: it was
/// started by [`unlock`]. `None` for any other. A program calls this first of all.
pub fn run_if_worker() -> Option<ExitCode> {
    let mut args = std::env::args().skip(1);
    if args.next()? != ARGUMENT {
        return None;
    }
    std::thread::spawn(|| {
        std::thread::sleep(LIMIT);
        println!("\n{MARK}error: the Steam client didn't answer");
        std::process::exit(1);
    });
    let answer = match work(args.next().as_deref(), &mut std::io::stdin().lock()) {
        Ok(()) => "ok".to_owned(),
        Err(e) => format!("error: {e}"),
    };
    println!("\n{MARK}{answer}");
    Some(ExitCode::SUCCESS)
}

fn work(app_id: Option<&str>, input: &mut impl Read) -> Result<(), Error> {
    let bad = |what: &str| Error::Worker(format!("the unlocking process was given no {what}"));
    let app_id = app_id
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| bad("app"))?;
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    let mut lines = text.lines();
    let library = lines.next().ok_or_else(|| bad("library"))?;
    let steam_id = lines
        .next()
        .and_then(|id| id.parse().ok())
        .ok_or_else(|| bad("account"))?;
    let names: Vec<String> = lines.map(str::to_owned).collect();
    sdk::unlock(Path::new(library), app_id, steam_id, &names)
}

/// Unlocks the achievements `names` of `app_id` on the account `steam_id`, through the running
/// Steam client whose library is at `library`. Steam shows the game as running for a moment.
///
/// # Errors
///
/// [`Error::Spawn`] when the child process can't be run; [`Error::Worker`] with what it said.
pub fn unlock(library: &Path, app_id: u32, steam_id: u64, names: &[String]) -> Result<(), Error> {
    let program = std::env::current_exe()?;
    unlock_with(&program, library, app_id, steam_id, names)
}

fn unlock_with(
    program: &Path,
    library: &Path,
    app_id: u32,
    steam_id: u64,
    names: &[String],
) -> Result<(), Error> {
    let input = input(library, steam_id, names)?;
    let mut child = Command::new(program)
        .arg(ARGUMENT)
        .arg(app_id.to_string())
        .env("SteamAppId", app_id.to_string())
        .env_remove("SteamGameId")
        .env_remove("SteamOverlayGameId")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        // A child that died early says why below, or its exit status does.
        let _ = stdin.write_all(input.as_bytes());
    }
    let output = child.wait_with_output()?;
    let text = String::from_utf8_lossy(&output.stdout);
    match text.lines().rev().find_map(|line| line.strip_prefix(MARK)) {
        Some("ok") => Ok(()),
        Some(answer) => {
            let reason = answer.strip_prefix("error: ").unwrap_or(answer);
            Err(Error::Worker(reason.to_owned()))
        }
        None => Err(Error::Worker(format!(
            "the unlocking process ended without an answer ({})",
            output.status
        ))),
    }
}

/// The child's input. A line break in a name would make two of it.
fn input(library: &Path, steam_id: u64, names: &[String]) -> Result<String, Error> {
    let library = library
        .to_str()
        .filter(|path| !path.contains('\n'))
        .ok_or_else(|| Error::Load {
            path: PathBuf::from(library),
            reason: "its path isn't plain text".into(),
        })?;
    if let Some(name) = names.iter().find(|name| name.contains(['\n', '\r'])) {
        return Err(Error::Achievement(name.escape_default().to_string()));
    }
    let mut lines = vec![library.to_owned(), steam_id.to_string()];
    lines.extend_from_slice(names);
    Ok(lines.join("\n"))
}
