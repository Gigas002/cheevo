use super::*;
use crate::testing::draw;

#[test]
fn the_content_is_between_the_title_and_the_status() {
    let props = Props {
        title: "Games".into(),
        status: Status::Error("it broke because of something long".into()),
        hints: vec![Hint::new("q", "quit")],
    };
    let mut content = Rect::default();
    let text = draw(22, 8, |frame| content = render(&props, frame));
    assert!(
        text.contains(" Games ") && text.contains("q quit"),
        "{text}"
    );
    assert!(
        text.contains("something long"),
        "a long error wraps: {text}"
    );
    assert_eq!(content, Rect::new(1, 1, 20, 3));
}

#[test]
fn the_spinner_turns_with_the_time() {
    let at = |ms| Status::busy("Loading", Duration::from_millis(ms));
    assert_eq!(at(0), Status::Busy("| Loading".into()));
    assert_eq!(at(160), Status::Busy("/ Loading".into()));
    assert_eq!(at(600), at(0));
}
