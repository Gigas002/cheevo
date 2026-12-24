use super::*;

fn found(query: &str) -> Vec<u32> {
    let games = [
        Game::new(400, "Portal"),
        Game::new(620, "Portal 2"),
        Game::new(1145360, "Hades"),
    ];
    search(&games, query).iter().map(|g| g.app_id).collect()
}

#[test]
fn a_query_matches_every_word_in_any_case_or_the_app_id() {
    assert_eq!(found(""), [400, 620, 1145360]);
    assert_eq!(found("PORT"), [400, 620]);
    assert_eq!(found("2 portal"), [620]);
    assert_eq!(found(" 1145360 "), [1145360]);
    assert_eq!(
        found("114"),
        [] as [u32; 0],
        "part of an app ID is no match"
    );
}

#[test]
fn a_game_without_a_name_is_called_by_its_app_id() {
    assert_eq!(Game::new(7, " ").name, "App 7");
}
