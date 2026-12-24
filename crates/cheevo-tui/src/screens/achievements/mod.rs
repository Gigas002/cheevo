//! A game's achievements: choose the locked ones to unlock, look the choice over, send it.
//!
//! ```text
//! ┌ Portal 2 ─────────────────────────────────────┐
//! │Unlocked ██████░░░░░░░░░░░░░░░░░░░░░░░░░ 12/51 │
//! │[x] Wake Up Call  Survive…      2023-11-14 91% │
//! │[+] You Monster  Reunite…                  80% │
//! │[ ] Undiscouraged  Complete…               79% │
//! │[!] Set by the game's server                1% │
//! │                                               │
//! │Space choose  a all  l locked  u unlock 1      │
//! └───────────────────────────────────────────────┘
//! ```
//!
//! `u` opens a dialog that names what will be unlocked; nothing is sent before its yes.

use std::collections::BTreeSet;

use cheevo_app::worker::Request;
use cheevo_app::{Error, Outcome};
use cheevo_config::UnlockVia;
use cheevo_core::{Achievement, Game, Selection, printable};

use super::{Action, move_cursor};
use crate::ui::input::Key;

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// What the worker is doing for this screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Busy {
    Loading,
    Unlocking,
}

/// How the last thing went.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Notice {
    Info(String),
    Error(String),
}

/// The screen's state.
#[derive(Debug, Clone, PartialEq)]
pub struct Achievements {
    game: Game,
    via: UnlockVia,
    all: Vec<Achievement>,
    /// API names chosen to be unlocked.
    chosen: BTreeSet<String>,
    locked_only: bool,
    cursor: usize,
    /// The dialog is open.
    reviewing: bool,
    busy: Option<Busy>,
    notice: Option<Notice>,
}

impl Achievements {
    /// The screen of `game`, waiting for its achievements.
    pub fn new(game: Game, via: UnlockVia) -> Self {
        Self {
            game,
            via,
            all: Vec::new(),
            chosen: BTreeSet::new(),
            locked_only: false,
            cursor: 0,
            reviewing: false,
            busy: Some(Busy::Loading),
            notice: None,
        }
    }

    /// The game.
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// The achievements came, or didn't.
    pub fn loaded(&mut self, result: Result<Vec<Achievement>, Error>) {
        self.busy = None;
        match result {
            Ok(all) => self.replace(all),
            Err(e) => self.notice = Some(Notice::Error(e.to_string())),
        }
    }

    /// The unlocking is over.
    pub fn unlocked(&mut self, result: Result<Outcome, Error>) {
        self.busy = None;
        self.notice = Some(match result {
            Ok(outcome) => {
                self.replace(outcome.achievements);
                if outcome.refused.is_empty() {
                    Notice::Info(format!("Unlocked {}", outcome.unlocked.len()))
                } else {
                    Notice::Error(format!(
                        "Unlocked {}, but Steam didn't take {}",
                        outcome.unlocked.len(),
                        printable(&outcome.refused.join(", "))
                    ))
                }
            }
            Err(e) => Notice::Error(e.to_string()),
        });
    }

    fn replace(&mut self, all: Vec<Achievement>) {
        self.all = all;
        let all = &self.all;
        self.chosen
            .retain(|name| all.iter().any(|a| a.can_unlock() && a.api_name == *name));
        self.keep_cursor();
    }

    fn keep_cursor(&mut self) {
        self.cursor = self.cursor.min(self.visible().len().saturating_sub(1));
    }

    fn visible(&self) -> Vec<&Achievement> {
        let shown = |a: &&Achievement| !self.locked_only || a.unlocked.is_none();
        self.all.iter().filter(shown).collect()
    }

    /// The chosen achievements, in the game's order.
    fn to_unlock(&self) -> impl Iterator<Item = &Achievement> {
        self.all
            .iter()
            .filter(|a| self.chosen.contains(&a.api_name))
    }

    /// Handles a key.
    pub fn key(&mut self, key: Key) -> Action {
        if self.reviewing {
            return self.review_key(key);
        }
        if let Some(cursor) = move_cursor(key, self.cursor, self.visible().len()) {
            self.cursor = cursor;
            return Action::None;
        }
        match key {
            Key::Char('q') | Key::Esc => return Action::Back,
            Key::Char('l') => {
                self.locked_only = !self.locked_only;
                self.keep_cursor();
            }
            _ if self.busy.is_some() => {}
            Key::Char(' ') => self.toggle(),
            Key::Char('a') => self.toggle_all(),
            Key::Char('u') | Key::Enter if !self.chosen.is_empty() => self.reviewing = true,
            Key::Char('r') => {
                self.busy = Some(Busy::Loading);
                self.notice = None;
                return Action::Send(Request::Achievements(self.game.app_id));
            }
            _ => {}
        }
        Action::None
    }

    fn review_key(&mut self, key: Key) -> Action {
        match key {
            // Not Enter, which opens the dialog: pressed twice it would unlock unread.
            Key::Char('y') => {
                self.reviewing = false;
                self.busy = Some(Busy::Unlocking);
                self.notice = None;
                let names = self.to_unlock().map(|a| a.api_name.clone()).collect();
                Action::Send(Request::Unlock(self.game.app_id, Selection::Named(names)))
            }
            Key::Char('n' | 'q') | Key::Esc => {
                self.reviewing = false;
                Action::None
            }
            _ => Action::None,
        }
    }

    fn toggle(&mut self) {
        let Some(at) = self.visible().get(self.cursor).copied().cloned() else {
            return;
        };
        self.notice = None;
        if at.can_unlock() {
            if !self.chosen.remove(&at.api_name) {
                self.chosen.insert(at.api_name);
            }
        } else if at.protected && at.unlocked.is_none() {
            let why = "Only the game's servers can unlock this one";
            self.notice = Some(Notice::Error(why.into()));
        }
    }

    /// Chooses all that can be unlocked, or none if all are chosen.
    fn toggle_all(&mut self) {
        let can = self.all.iter().filter(|a| a.can_unlock());
        let all: BTreeSet<String> = can.map(|a| a.api_name.clone()).collect();
        self.chosen = if self.chosen == all {
            BTreeSet::new()
        } else {
            all
        };
    }
}
