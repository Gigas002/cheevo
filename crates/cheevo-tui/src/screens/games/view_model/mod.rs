//! The library as plain values; drawn by [`super::view`].

use std::time::Duration;

use cheevo_tui_ui::atoms::hint::Hint;
use cheevo_tui_ui::molecules::list::Row;

use super::Games;
use crate::widgets::chrome::{Props, Status};

/// What the library shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GamesVm {
    /// The title, status and hints.
    pub chrome: Props,
    /// The search line, when there is a search.
    pub search: Option<String>,
    /// The games found.
    pub rows: Vec<Row>,
    /// The cursor's row.
    pub cursor: usize,
}

/// The view of `games` at `now`.
pub fn build(games: &Games, now: Duration) -> GamesVm {
    let found = games.found();
    let total = games.games.as_ref().map_or(0, Vec::len);
    let status = match (&games.games, &games.error) {
        (None, _) => Status::busy("Loading your games", now),
        (_, Some(error)) => Status::Error(error.clone()),
        (Some(all), None) if all.is_empty() => {
            Status::Info("No games with achievements on this account".into())
        }
        _ if found.is_empty() => Status::Info("No game matches the search".into()),
        _ => Status::None,
    };
    let title = if games.query.is_empty() {
        format!("cheevo: {total} games")
    } else {
        format!("cheevo: {} of {total} games", found.len())
    };
    let open = Hint::new("Enter", "open").enabled(!found.is_empty());
    let hints = if games.searching {
        vec![open, Hint::new("Esc", "clear the search")]
    } else {
        vec![
            open,
            Hint::new("/", "search"),
            Hint::new("r", "reload").enabled(games.games.is_some()),
            Hint::new("q", "quit"),
        ]
    };
    let cursor = if games.searching { "_" } else { "" };
    GamesVm {
        chrome: Props {
            title,
            status,
            hints,
        },
        search: (games.searching || !games.query.is_empty())
            .then(|| format!("/{}{cursor}", games.query)),
        rows: found
            .iter()
            .map(|game| Row {
                text: game.name.clone(),
                right: game.app_id.to_string(),
                ..Row::default()
            })
            .collect(),
        cursor: games.cursor,
    }
}
