//! The sign-in as plain values; drawn by [`super::view`].

use std::time::Duration;

use cheevo_tui_ui::atoms::hint::Hint;

use super::Login;
use crate::widgets::chrome::{Props, Status};

/// What the sign-in shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LoginVm {
    /// The title, status and hints.
    pub chrome: Props,
    /// The QR code's lines; none when there is no code to show.
    pub code: Vec<String>,
    /// Shown instead of a code there is no room for.
    pub no_room: String,
}

/// The view of `login` at `now`.
pub fn build(login: &Login, now: Duration) -> LoginVm {
    let (status, code, no_room) = match login {
        Login::Connecting => (
            Status::busy("Connecting to Steam", now),
            vec![],
            String::new(),
        ),
        Login::Code { lines, address } => (
            Status::busy("Scan the code with the Steam app on your phone", now),
            lines.clone(),
            format!("Make the window bigger to see the QR code, or open {address} on your phone"),
        ),
        Login::Scanned => (
            Status::busy("Scanned; approve it in the Steam app", now),
            vec![],
            String::new(),
        ),
        Login::Failed(reason) => (Status::Error(reason.clone()), vec![], String::new()),
    };
    let mut hints = vec![Hint::new("q", "quit")];
    if matches!(login, Login::Failed(_)) {
        hints.insert(0, Hint::new("Enter", "try again"));
    }
    LoginVm {
        chrome: Props {
            title: "cheevo: sign in to Steam".into(),
            status,
            hints,
        },
        code,
        no_room,
    }
}
