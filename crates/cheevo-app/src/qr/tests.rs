use super::*;

#[test]
fn a_code_is_a_square_with_a_blank_margin() {
    let lines = lines("https://s.team/q/1/1234567890").unwrap();
    let width = lines[0].chars().count();
    assert!(lines.iter().all(|line| line.chars().count() == width));
    assert_eq!(lines.len(), width.div_ceil(2), "a cell is two modules high");
    assert!(lines[0].trim().is_empty(), "a scanner needs the margin");
    assert!(lines[4].contains('█'));
}

#[test]
fn an_address_too_long_for_a_code_gives_none() {
    assert_eq!(lines(&"x".repeat(5000)), None);
}
