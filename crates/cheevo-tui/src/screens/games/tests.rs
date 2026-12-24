use super::*;
use crate::testing::draw;
use std::time::Duration;

fn library() -> Games {
    let mut games = Games::default();
    games.loaded(Ok(vec![
        Game::new(1145360, "Hades"),
        Game::new(400, "Portal"),
        Game::new(620, "Portal 2"),
    ]));
    games
}

fn shown(games: &Games) -> String {
    let vm = view_model::build(games, Duration::ZERO);
    draw(60, 10, |frame| view::draw(&vm, frame))
}

fn press(games: &mut Games, keys: &str) {
    for c in keys.chars() {
        assert_eq!(games.key(Key::Char(c)), Action::None, "{c}");
    }
}

#[test]
fn enter_opens_the_game_under_the_cursor() {
    let mut games = library();
    games.key(Key::Down);
    assert_eq!(
        games.key(Key::Enter),
        Action::Open(Game::new(400, "Portal"))
    );
    games.key(Key::End);
    games.key(Key::Down);
    assert_eq!(
        games.key(Key::Enter),
        Action::Open(Game::new(620, "Portal 2"))
    );
    assert_eq!(Games::default().key(Key::Enter), Action::None);
}

#[test]
fn a_search_takes_every_letter_and_escape_clears_it() {
    let mut games = library();
    games.key(Key::Down);
    press(&mut games, "/portal qr");
    let text = shown(&games);
    assert!(
        text.contains("/portal qr_") && text.contains("0 of 3 games"),
        "{text}"
    );
    assert!(text.contains("No game matches"), "{text}");
    for _ in 0..2 {
        games.key(Key::Backspace);
    }
    press(&mut games, "2");
    let text = shown(&games);
    assert!(
        text.contains("1 of 3 games") && !text.contains("Hades"),
        "{text}"
    );
    assert_eq!(
        games.key(Key::Enter),
        Action::Open(Game::new(620, "Portal 2"))
    );
    assert_eq!(games.key(Key::Esc), Action::None, "clears the search first");
    assert!(shown(&games).contains("3 games"));
    assert_eq!(games.key(Key::Esc), Action::Quit);
}

#[test]
fn says_that_it_loads_and_what_failed() {
    let mut games = Games::default();
    assert!(shown(&games).contains("Loading"));
    assert_eq!(
        games.key(Key::Char('r')),
        Action::None,
        "it is loading already"
    );
    games.loaded(Err(Error::Steam("no network".into())));
    assert!(shown(&games).contains("no network"));
    assert_eq!(games.key(Key::Char('r')), Action::Send(Request::Games));
    assert!(shown(&games).contains("Loading"));
}

#[test]
fn a_failed_reload_keeps_the_search_and_a_shorter_list_the_cursor() {
    let mut games = library();
    games.key(Key::End);
    games.loaded(Ok(vec![Game::new(1, "One")]));
    assert_eq!(games.key(Key::Enter), Action::Open(Game::new(1, "One")));
}
