//! Signing in, by a QR code the Steam app on the phone scans.
//!
//! ```text
//! ┌ cheevo: sign in to Steam ─────────┐
//! │            ▄▄▄▄▄▄▄ ▄ ▄▄▄▄▄▄▄      │
//! │            █ ▄▄▄ █ ▀ █ ▄▄▄ █      │
//! │            █ ███ █ ▄ █ ███ █      │
//! │                                   │
//! │| Scan the code with the Steam app │
//! │q quit                             │
//! └───────────────────────────────────┘
//! ```

use cheevo_app::worker::Request;
use cheevo_app::{Error, QrEvent, qr};

use super::Action;
use crate::ui::input::Key;

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// How far the sign-in is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Login {
    /// Asking Steam for a code.
    #[default]
    Connecting,
    /// Showing a code.
    Code {
        /// Its lines.
        lines: Vec<String>,
        /// The address in it.
        address: String,
    },
    /// Scanned; waiting for the approval.
    Scanned,
    /// It failed, for this reason.
    Failed(String),
}

impl Login {
    /// A step of the sign-in.
    pub fn progress(&mut self, event: QrEvent) {
        *self = match event {
            QrEvent::Code(address) => Self::Code {
                lines: qr::lines(&address).unwrap_or_default(),
                address,
            },
            QrEvent::Scanned => Self::Scanned,
        };
    }

    /// The sign-in failed.
    pub fn fail(&mut self, error: &Error) {
        *self = Self::Failed(error.to_string());
    }

    /// Handles a key.
    pub fn key(&mut self, key: Key) -> Action {
        match key {
            Key::Char('q') | Key::Esc => Action::Quit,
            Key::Enter if matches!(self, Self::Failed(_)) => {
                *self = Self::Connecting;
                Action::Send(Request::Login)
            }
            _ => Action::None,
        }
    }
}
