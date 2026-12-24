use super::*;

#[test]
fn control_characters_become_spaces() {
    assert_eq!(printable("a\u{1b}[31mb\nc\u{9b}d"), "a [31mb c d");
    assert_eq!(printable("Pokémon ポケモン"), "Pokémon ポケモン");
}
