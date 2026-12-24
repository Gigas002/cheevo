use super::*;
use crate::testing::draw;
use cheevo_core::Unlock;
use std::time::Duration;

fn named(name: &str) -> Achievement {
    Achievement {
        api_name: name.into(),
        name: format!("The {name}"),
        ..Achievement::default()
    }
}

fn achievements() -> Vec<Achievement> {
    vec![
        Achievement {
            unlocked: Some(Unlock {
                time: Some(1_700_000_000),
            }),
            global_percent: Some(91.0),
            ..named("DONE")
        },
        named("B"),
        Achievement {
            protected: true,
            ..named("SERVER")
        },
        Achievement {
            hidden: true,
            ..named("A")
        },
    ]
}

fn screen() -> Achievements {
    let mut screen = Achievements::new(Game::new(620, "Portal 2"), UnlockVia::Network);
    screen.loaded(Ok(achievements()));
    screen
}

fn shown(screen: &Achievements) -> String {
    let vm = view_model::build(screen, Duration::ZERO);
    draw(80, 14, |frame| view::draw(&vm, frame))
}

fn unlock(names: &[&str]) -> Action {
    let names = names.iter().map(ToString::to_string).collect();
    Action::Send(Request::Unlock(620, Selection::Named(names)))
}

#[test]
fn shows_each_state_and_the_progress() {
    let text = shown(&screen());
    for part in ["Portal 2", " 1/4", "[x] The DONE", "2023-11-14  91.0%"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    for part in [
        "[ ] The B",
        "[!] The SERVER",
        "[ ] The A  (hidden)",
        "unlock 0",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn nothing_is_sent_before_the_yes() {
    let mut screen = screen();
    assert_eq!(screen.key(Key::Char('u')), Action::None);
    assert!(!screen.reviewing, "nothing is chosen");
    screen.key(Key::Down);
    assert_eq!(screen.key(Key::Char(' ')), Action::None);
    assert!(shown(&screen).contains("[+] The B"));
    assert_eq!(screen.key(Key::Char('u')), Action::None);
    let text = shown(&screen);
    assert!(
        text.contains("Unlock 1?") && text.contains("can't undo"),
        "{text}"
    );
    assert_eq!(screen.key(Key::Esc), Action::None);
    assert!(
        !screen.reviewing && !screen.chosen.is_empty(),
        "the choice stays"
    );
    screen.key(Key::Enter);
    assert_eq!(screen.key(Key::Enter), Action::None, "only y is a yes");
    assert!(screen.reviewing);
    assert_eq!(screen.key(Key::Char('y')), unlock(&["B"]));
    assert!(shown(&screen).contains("Unlocking"));
}

#[test]
fn only_what_can_be_unlocked_is_chosen() {
    let mut screen = screen();
    screen.key(Key::Char(' '));
    assert!(screen.chosen.is_empty(), "unlocked already");
    screen.cursor = 2;
    screen.key(Key::Char(' '));
    assert!(screen.chosen.is_empty());
    assert!(shown(&screen).contains("Only the game's servers"));
    screen.key(Key::Char('a'));
    screen.key(Key::Char('u'));
    assert_eq!(
        screen.key(Key::Char('y')),
        unlock(&["B", "A"]),
        "the game's order"
    );
}

#[test]
fn choosing_all_twice_chooses_none() {
    let mut screen = screen();
    screen.key(Key::Char('a'));
    assert_eq!(screen.chosen.len(), 2);
    screen.key(Key::Char('a'));
    assert!(screen.chosen.is_empty());
}

#[test]
fn while_busy_nothing_more_can_be_chosen_or_sent() {
    let mut screen = screen();
    screen.key(Key::Char('a'));
    screen.key(Key::Char('u'));
    screen.key(Key::Char('y'));
    for key in [Key::Char('u'), Key::Char('a'), Key::Char('r'), Key::Enter] {
        assert_eq!(screen.key(key), Action::None);
    }
    assert!(!screen.reviewing && screen.chosen.len() == 2);
    assert_eq!(screen.key(Key::Char('q')), Action::Back);
}

#[test]
fn afterwards_it_says_what_steam_took() {
    let mut screen = screen();
    screen.key(Key::Char('a'));
    let mut after = achievements();
    after[1].unlocked = Some(Unlock { time: None });
    screen.unlocked(Ok(Outcome {
        unlocked: vec!["B".into()],
        refused: vec!["A".into()],
        achievements: after,
        ..Outcome::default()
    }));
    let text = shown(&screen);
    assert!(
        text.contains("Unlocked 1, but Steam didn't take A"),
        "{text}"
    );
    assert!(
        text.contains("[x] The B") && text.contains(" 2/4"),
        "{text}"
    );
    assert_eq!(screen.chosen, ["A".to_owned()].into(), "only what is left");
    screen.unlocked(Err(Error::Steam("no network".into())));
    assert!(shown(&screen).contains("no network"));
    assert_eq!(screen.all.len(), 4, "a failure keeps the list");
}

#[test]
fn showing_only_the_locked_keeps_the_cursor_on_a_row() {
    let mut screen = screen();
    screen.key(Key::End);
    screen.key(Key::Char('l'));
    assert_eq!(screen.cursor, 2);
    let text = shown(&screen);
    assert!(
        !text.contains("The DONE") && text.contains("show all"),
        "{text}"
    );
}

#[test]
fn a_long_game_name_never_hides_the_warning() {
    let game = Game::new(620, &"Long Name ".repeat(12));
    for via in [UnlockVia::Network, UnlockVia::SteamClient] {
        let mut screen = Achievements::new(game.clone(), via);
        screen.loaded(Ok(achievements()));
        screen.key(Key::Char('a'));
        screen.key(Key::Char('u'));
        let text = shown(&screen);
        assert!(text.contains("cheevo can't undo it."), "{text}");
    }
}
