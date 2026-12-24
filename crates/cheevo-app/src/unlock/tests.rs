use super::*;
use crate::steam::FakeSteam;
use cheevo_core::{PlanError, Unlock};

fn steam() -> FakeSteam {
    let named = |name: &str| Achievement {
        api_name: name.into(),
        ..Achievement::default()
    };
    FakeSteam {
        account: Some("me".into()),
        achievements: vec![
            named("A"),
            Achievement {
                unlocked: Some(Unlock { time: None }),
                ..named("DONE")
            },
            named("B"),
        ],
        ..FakeSteam::default()
    }
}

fn named(names: &[&str]) -> Selection {
    Selection::Named(names.iter().map(ToString::to_string).collect())
}

#[test]
fn only_what_is_locked_is_sent() {
    let mut steam = steam();
    let outcome = unlock(&mut steam, 1, &named(&["A", "DONE"])).unwrap();
    assert_eq!(steam.sent, ["A"]);
    assert_eq!(outcome.unlocked, ["A"]);
    assert_eq!(outcome.already, ["DONE"]);
    assert!(outcome.refused.is_empty());
}

#[test]
fn what_steam_ignored_is_reported_as_refused() {
    let mut steam = steam();
    steam.ignored = vec!["B".into()];
    let outcome = unlock(&mut steam, 1, &Selection::All).unwrap();
    assert_eq!(outcome.unlocked, ["A"]);
    assert_eq!(outcome.refused, ["B"]);
}

#[test]
fn nothing_is_sent_for_a_wrong_or_an_empty_selection() {
    let mut steam = steam();
    let error = unlock(&mut steam, 1, &named(&["A", "NOPE"])).unwrap_err();
    assert_eq!(error, PlanError::Unknown(vec!["NOPE".into()]).into());
    let outcome = unlock(&mut steam, 1, &named(&["DONE"])).unwrap();
    assert_eq!(outcome.already, ["DONE"]);
    assert!(steam.sent.is_empty());
}

#[test]
fn the_library_is_sorted_by_name_in_any_case() {
    let mut steam = steam();
    steam.games = vec![Game::new(1, "b"), Game::new(2, "C"), Game::new(3, "A")];
    let ids: Vec<u32> = library(&mut steam)
        .unwrap()
        .iter()
        .map(|g| g.app_id)
        .collect();
    assert_eq!(ids, [3, 1, 2]);
}
