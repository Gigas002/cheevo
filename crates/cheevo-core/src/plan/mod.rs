//! What to unlock: the user's selection checked against the game's achievements, before
//! anything is sent.

use crate::Achievement;

#[cfg(test)]
mod tests;

/// Which achievements the user wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    /// Every one that can be unlocked.
    All,
    /// These, by API name.
    Named(Vec<String>),
}

/// What unlocking a selection comes to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// To unlock, by API name, in the game's order.
    pub unlock: Vec<String>,
    /// Selected but unlocked already.
    pub already: Vec<String>,
}

/// A selection that can't be unlocked as a whole. Nothing of it is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    /// The game has no such achievements.
    #[error("the game has no achievement {}", .0.join(", "))]
    Unknown(Vec<String>),
    /// Only the game's servers or its publisher may set these.
    #[error("protected by the game, Steam accepts them only from its servers: {}", .0.join(", "))]
    Protected(Vec<String>),
}

/// Checks `selection` against a game's `achievements`.
///
/// # Errors
///
/// [`PlanError`] when it names an achievement that doesn't exist or is protected.
/// [`Selection::All`] leaves protected ones out instead.
pub fn plan(achievements: &[Achievement], selection: &Selection) -> Result<Plan, PlanError> {
    let names = match selection {
        Selection::All => {
            let unlock = achievements.iter().filter(|a| a.can_unlock());
            return Ok(Plan {
                unlock: unlock.map(|a| a.api_name.clone()).collect(),
                already: Vec::new(),
            });
        }
        Selection::Named(names) => names,
    };
    let unknown: Vec<String> = names
        .iter()
        .filter(|name| !achievements.iter().any(|a| a.api_name == **name))
        .cloned()
        .collect();
    if !unknown.is_empty() {
        return Err(PlanError::Unknown(unknown));
    }
    let mut plan = Plan::default();
    let mut protected = Vec::new();
    for achievement in achievements.iter().filter(|a| names.contains(&a.api_name)) {
        let list = if achievement.unlocked.is_some() {
            &mut plan.already
        } else if achievement.protected {
            &mut protected
        } else {
            &mut plan.unlock
        };
        list.push(achievement.api_name.clone());
    }
    if protected.is_empty() {
        Ok(plan)
    } else {
        Err(PlanError::Protected(protected))
    }
}
