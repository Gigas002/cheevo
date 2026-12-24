use super::*;
use crate::{library, unlock};
use cheevo_core::Selection;

#[test]
fn shows_every_state_an_achievement_can_be_in() {
    let mut demo = Demo::default();
    let games = library(&mut demo).unwrap();
    let mut read = |game: &Game| demo.achievements(game.app_id).unwrap();
    let all: Vec<Achievement> = games.iter().flat_map(&mut read).collect();
    assert!(all.iter().any(|a| a.unlocked.is_some()));
    assert!(all.iter().any(Achievement::can_unlock));
    assert!(all.iter().any(|a| a.protected));
    assert!(all.iter().any(|a| a.hidden));
    assert!(games.iter().any(|game| read(game).is_empty()));
}

#[test]
fn unlocking_lasts_until_the_next_demo_and_changes_one_game() {
    let mut demo = Demo::default();
    let outcome = unlock(&mut demo, 1, &Selection::All).unwrap();
    assert_eq!(outcome.unlocked, ["STORM", "CELLAR"]);
    assert_eq!(outcome.refused, [REFUSED]);
    let fresh = Demo::default().achievements(1).unwrap();
    assert_eq!(demo.achievements(1).unwrap(), outcome.achievements);
    assert_ne!(fresh, outcome.achievements);
    let other = Demo::default().achievements(2).unwrap();
    assert_eq!(demo.achievements(2).unwrap(), other);
    assert!(demo.achievements(99).is_err());
}
