use super::*;

fn row(mark: &str, text: &str, note: &str, right: &str) -> Row {
    Row {
        mark: mark.into(),
        text: text.into(),
        note: note.into(),
        right: right.into(),
        ..Row::default()
    }
}

fn drawn(rows: &[Row], cursor: usize, width: u16, height: u16) -> Buffer {
    let area = Rect::new(0, 0, width, height);
    let mut buf = Buffer::empty(area);
    List::new(rows, cursor).render(area, &mut buf);
    buf
}

fn lines(buf: &Buffer) -> Vec<String> {
    let cells = |y| (0..buf.area.width).map(move |x| buf[(x, y)].symbol());
    (0..buf.area.height).map(|y| cells(y).collect()).collect()
}

#[test]
fn a_row_keeps_its_right_edge_and_cuts_the_rest() {
    let rows = [row("[x]", "Winner", "Win once", "12.5%")];
    assert_eq!(
        lines(&drawn(&rows, 0, 30, 1)),
        ["[x] Winner  Win once     12.5%"]
    );
    assert_eq!(lines(&drawn(&rows, 0, 18, 1)), ["[x] Winner   12.5%"]);
    assert_eq!(lines(&drawn(&rows, 0, 5, 1)), ["[x] W"]);
    let wide = [row("", "ポケモン", "", "9")];
    assert_eq!(drawn(&wide, 0, 6, 1)[(5, 0)].symbol(), "9");
}

#[test]
fn it_scrolls_to_keep_the_cursor_in_view() {
    let rows: Vec<Row> = (0..10).map(|i| row("", &i.to_string(), "", "")).collect();
    for (cursor, shown) in [(0, "012"), (1, "012"), (5, "456"), (9, "789"), (99, "789")] {
        assert_eq!(
            lines(&drawn(&rows, cursor, 1, 3)).concat(),
            shown,
            "{cursor}"
        );
    }
    let buf = drawn(&rows, 5, 1, 3);
    let reversed = |y| buf[(0, y)].style().add_modifier == theme::cursor().add_modifier;
    assert_eq!(
        [reversed(0), reversed(1), reversed(2)],
        [false, true, false]
    );
}

#[test]
fn no_rows_or_no_room_draws_nothing() {
    assert_eq!(lines(&drawn(&[], 0, 3, 1)), ["   "]);
    assert!(lines(&drawn(&[row("", "a", "", "")], 0, 0, 0)).is_empty());
}
