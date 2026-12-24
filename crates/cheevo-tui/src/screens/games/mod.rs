//! The library: every game with achievements or stats, and a search over it.
//!
//! ```text
//! ┌ cheevo: 2 of 210 games ───────────┐
//! │/portal                            │
//! │Portal                          400│
//! │Portal 2                        620│
//! │                                   │
//! │Enter open  / search  r reload     │
//! └───────────────────────────────────┘
//! ```

use cheevo_app::Error;
use cheevo_app::worker::Request;
use cheevo_core::{Game, search};

use super::{Action, move_cursor};
use crate::ui::input::Key;

#[cfg(test)]
mod tests;
pub mod view;
pub mod view_model;

/// The library's state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Games {
    games: Option<Vec<Game>>,
    error: Option<String>,
    query: String,
    searching: bool,
    cursor: usize,
}

impl Games {
    /// The library came, or didn't.
    pub fn loaded(&mut self, result: Result<Vec<Game>, Error>) {
        match result {
            Ok(games) => {
                self.games = Some(games);
                self.error = None;
            }
            Err(e) => {
                self.games = Some(self.games.take().unwrap_or_default());
                self.error = Some(e.to_string());
            }
        }
        self.cursor = self.cursor.min(self.found().len().saturating_sub(1));
    }

    /// The games the search finds.
    fn found(&self) -> Vec<&Game> {
        search(self.games.as_deref().unwrap_or_default(), &self.query)
    }

    fn edit(&mut self, edit: impl FnOnce(&mut String)) -> Action {
        edit(&mut self.query);
        self.cursor = 0;
        Action::None
    }

    /// Handles a key. While searching, letters go to the search.
    pub fn key(&mut self, key: Key) -> Action {
        if let Some(cursor) = move_cursor(key, self.cursor, self.found().len()) {
            self.cursor = cursor;
            return Action::None;
        }
        match key {
            Key::Enter => {
                self.searching = false;
                let game = self.found().get(self.cursor).map(|game| (*game).clone());
                game.map_or(Action::None, Action::Open)
            }
            Key::Esc if self.searching || !self.query.is_empty() => {
                self.searching = false;
                self.edit(String::clear)
            }
            Key::Char(c) if self.searching => self.edit(|query| query.push(c)),
            Key::Backspace if self.searching => self.edit(|query| {
                query.pop();
            }),
            Key::Char('/') => {
                self.searching = true;
                Action::None
            }
            Key::Char('r') if self.games.is_some() => {
                self.games = None;
                self.error = None;
                Action::Send(Request::Games)
            }
            Key::Char('q') | Key::Esc => Action::Quit,
            _ => Action::None,
        }
    }
}
