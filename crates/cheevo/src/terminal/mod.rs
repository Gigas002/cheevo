//! Questions to the user, as a port: the terminal, or a script in tests.

use std::io::{self, IsTerminal, Write};

/// Asks the user.
pub trait Ask {
    /// Whether there is a user to ask.
    fn interactive(&self) -> bool;
    /// Asks a yes-or-no question; anything but yes is no.
    fn confirm(&mut self, question: &str) -> io::Result<bool>;
    /// Asks for a password, without showing it.
    fn password(&mut self, question: &str) -> io::Result<String>;
}

/// The real terminal. Questions go to stderr, so they never mix with the output.
#[derive(Debug)]
pub struct Tty;

impl Ask for Tty {
    fn interactive(&self) -> bool {
        io::stdin().is_terminal() && io::stderr().is_terminal()
    }

    fn confirm(&mut self, question: &str) -> io::Result<bool> {
        eprint!("{question} [y/N] ");
        io::stderr().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
    }

    fn password(&mut self, question: &str) -> io::Result<String> {
        rpassword::prompt_password(question)
    }
}
