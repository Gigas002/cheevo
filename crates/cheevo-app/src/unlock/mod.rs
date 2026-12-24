//! The use cases: the library in reading order, and unlocking a selection.

use cheevo_core::{Achievement, Game, Selection, plan};

use crate::{Error, Steam};

#[cfg(test)]
mod tests;

/// The account's games, sorted by name.
///
/// # Errors
///
/// The [`Steam`] port's.
pub fn library(steam: &mut dyn Steam) -> Result<Vec<Game>, Error> {
    let mut games = steam.games()?;
    games.sort_by_cached_key(|game| (game.name.to_lowercase(), game.app_id));
    Ok(games)
}

/// What came of unlocking a selection.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// Unlocked now, by API name.
    pub unlocked: Vec<String>,
    /// Selected but unlocked before.
    pub already: Vec<String>,
    /// Sent, but still locked when read again: Steam didn't take them.
    pub refused: Vec<String>,
    /// The game's achievements afterwards.
    pub achievements: Vec<Achievement>,
}

/// Unlocks `selection` in a game. The achievements are read before, to check the selection
/// as it stands now, and after, so what is reported is what Steam has.
///
/// # Errors
///
/// [`Error::Plan`] when the selection can't be unlocked, with nothing sent; the [`Steam`]
/// port's.
pub fn unlock(steam: &mut dyn Steam, app_id: u32, selection: &Selection) -> Result<Outcome, Error> {
    let achievements = steam.achievements(app_id)?;
    let plan = plan(&achievements, selection)?;
    if plan.unlock.is_empty() {
        return Ok(Outcome {
            already: plan.already,
            achievements,
            ..Outcome::default()
        });
    }
    steam.unlock(app_id, &plan.unlock)?;
    let achievements = steam.achievements(app_id)?;
    let (unlocked, refused) = plan.unlock.into_iter().partition(|name| {
        achievements
            .iter()
            .any(|a| a.api_name == *name && a.unlocked.is_some())
    });
    Ok(Outcome {
        unlocked,
        already: plan.already,
        refused,
        achievements,
    })
}
