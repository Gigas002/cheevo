use super::*;
use crate::testing::draw;
use std::time::Duration;

fn shown(login: &Login, width: u16, height: u16) -> String {
    let vm = view_model::build(login, Duration::ZERO);
    draw(width, height, |frame| view::draw(&vm, frame))
}

#[test]
fn the_code_shows_whole_or_not_at_all() {
    let mut login = Login::default();
    login.progress(QrEvent::Code("https://s.team/q/1/2".into()));
    let text = shown(&login, 60, 24);
    assert!(
        text.contains('█') && text.contains("Scan the code"),
        "{text}"
    );
    let text = shown(&login, 60, 12);
    assert!(
        !text.contains('█') && text.contains("https://s.team/q/1/2"),
        "{text}"
    );
    login.progress(QrEvent::Scanned);
    let text = shown(&login, 60, 24);
    assert!(!text.contains('█') && text.contains("approve"), "{text}");
}

#[test]
fn a_failure_can_be_tried_again() {
    let mut login = Login::default();
    assert_eq!(login.key(Key::Enter), Action::None, "one is under way");
    login.fail(&Error::Steam("no network".into()));
    let text = shown(&login, 60, 12);
    assert!(
        text.contains("no network") && text.contains("Enter try again"),
        "{text}"
    );
    assert_eq!(login.key(Key::Enter), Action::Send(Request::Login));
    assert_eq!(login, Login::Connecting);
    assert_eq!(login.key(Key::Char('q')), Action::Quit);
}
