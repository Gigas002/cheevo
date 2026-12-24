//! Steam's answers and errors as cheevo's.

use cheevo_app::Error;
use cheevo_core::{Achievement, Game, Unlock, printable};
use gaki_steam_session as session;
use gaki_steam_stats::{Rarity, UserStats};
use gaki_steam_vent::{ConnectionError, LoginError};
use gaki_steam_vent_proto::steammessages_player_steamclient::CPlayer_GetOwnedGames_Response;

#[cfg(test)]
mod tests;

/// The games with achievements or stats; Steam marks those.
pub fn games(response: &CPlayer_GetOwnedGames_Response) -> Vec<Game> {
    response
        .games
        .iter()
        .filter(|game| game.has_community_visible_stats())
        .filter_map(|game| Some(Game::new(u32::try_from(game.appid()).ok()?, game.name())))
        .collect()
}

/// The schema's achievements with the account's state, in the schema's order. The texts are
/// Steam's localized ones where it gave any.
pub fn achievements(stats: &UserStats, rarities: &[Rarity], language: &str) -> Vec<Achievement> {
    stats
        .schema
        .achievements
        .iter()
        .map(|entry| {
            let rarity = rarities
                .iter()
                .find(|r| r.api_name.eq_ignore_ascii_case(&entry.api_name));
            let text = |shown: Option<&String>, own: Option<&str>| {
                let text = shown.map(String::as_str).filter(|text| !text.is_empty());
                printable(text.or(own).unwrap_or_default())
            };
            let name = text(rarity.map(|r| &r.name), entry.name.get(language));
            Achievement {
                name: if name.is_empty() {
                    entry.api_name.clone()
                } else {
                    name
                },
                description: text(
                    rarity.map(|r| &r.description),
                    entry.description.get(language),
                ),
                hidden: entry.hidden,
                protected: entry.permission.is_protected(),
                global_percent: rarity.map(|r| r.global_percent),
                unlocked: stats
                    .unlock(entry)
                    .map(|unlock| Unlock { time: unlock.time }),
                api_name: entry.api_name.clone(),
            }
        })
        .collect()
}

/// A session error: "not signed in" when signing in again is the way out.
pub fn session_error(error: session::Error) -> Error {
    match error {
        session::Error::NotSignedIn { .. }
        | session::Error::BadToken { .. }
        | session::Error::Resume(ConnectionError::LoginError(
            LoginError::InvalidCredentials | LoginError::AccessToken(_),
        )) => Error::NotSignedIn,
        other => Error::Steam(chain(&other)),
    }
}

/// That `what` failed because of `error`.
pub fn failed(what: &str, error: &dyn std::error::Error) -> Error {
    Error::Steam(format!("{what}: {}", chain(error)))
}

/// `error` with its causes on one line, a cause its wrapper already repeats left out.
pub fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let cause_text = cause.to_string();
        if !text.contains(&cause_text) {
            text = format!("{text}: {cause_text}");
        }
        source = cause.source();
    }
    text
}
