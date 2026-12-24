use super::*;

fn drawn(lines: usize, height: u16) -> String {
    let dialog = Dialog {
        title: "Sure?".into(),
        lines: (1..=lines).map(|i| format!("line {i}")).collect(),
        hints: vec![Hint::new("y", "yes")],
    };
    let area = Rect::new(0, 0, 20, height);
    let mut buf = Buffer::empty(area);
    dialog.render(area, &mut buf);
    let cells = |y| (0..20).map(move |x| (x, y));
    (0..height)
        .map(|y| cells(y).map(|at| buf[at].symbol()).collect::<String>() + "\n")
        .collect()
}

#[test]
fn shows_every_line_and_the_keys() {
    let text = drawn(2, 8);
    assert!(text.contains("Sure?") && text.contains("y yes"), "{text}");
    assert!(text.contains("line 1") && text.contains("line 2"), "{text}");
}

#[test]
fn says_how_much_it_has_no_room_for() {
    let text = drawn(10, 8);
    assert!(
        text.contains("line 3") && !text.contains("line 4"),
        "{text}"
    );
    assert!(text.contains("… and 7 more"), "{text}");
    assert!(text.contains("y yes"), "the keys always show: {text}");
}

#[test]
fn a_tiny_screen_is_no_crash() {
    for height in 0..5 {
        drawn(3, height);
    }
}
