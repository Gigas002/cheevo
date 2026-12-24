use super::*;
use crate::Unlock;

fn achievements() -> Vec<Achievement> {
    let named = |name: &str| Achievement {
        api_name: name.into(),
        ..Achievement::default()
    };
    let unlocked = Some(Unlock { time: None });
    vec![
        named("A"),
        Achievement {
            unlocked,
            ..named("DONE")
        },
        Achievement {
            protected: true,
            ..named("SERVER")
        },
        named("B"),
    ]
}

fn named(names: &[&str]) -> Selection {
    Selection::Named(names.iter().map(ToString::to_string).collect())
}

#[test]
fn all_is_what_can_be_unlocked() {
    let plan = plan(&achievements(), &Selection::All).unwrap();
    assert_eq!(plan.unlock, ["A", "B"]);
    assert!(plan.already.is_empty());
}

#[test]
fn a_selection_keeps_the_games_order_and_skips_what_is_unlocked() {
    let plan = plan(&achievements(), &named(&["B", "DONE", "A", "A"])).unwrap();
    assert_eq!(plan.unlock, ["A", "B"]);
    assert_eq!(plan.already, ["DONE"]);
}

#[test]
fn one_wrong_name_refuses_the_whole_selection() {
    assert_eq!(
        plan(&achievements(), &named(&["A", "a", "NOPE"])),
        Err(PlanError::Unknown(vec!["a".into(), "NOPE".into()]))
    );
    assert_eq!(
        plan(&achievements(), &named(&["A", "SERVER"])),
        Err(PlanError::Protected(vec!["SERVER".into()]))
    );
}
