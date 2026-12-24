use super::*;
use crate::unlock::tests::state;
use gaki_steam_vent::NetworkError;
use gaki_steam_vent_proto::steammessages_player_steamclient::cplayer_get_owned_games_response::Game as Owned;

#[test]
fn games_are_those_with_achievements_or_stats() {
    let owned = |id, name: &str, stats| Owned {
        appid: Some(id),
        name: Some(name.into()),
        has_community_visible_stats: Some(stats),
        ..Default::default()
    };
    let response = CPlayer_GetOwnedGames_Response {
        games: vec![
            owned(1, "One", true),
            owned(2, "Tool", false),
            owned(3, "", true),
        ],
        ..Default::default()
    };
    assert_eq!(
        games(&response),
        [Game::new(1, "One"), Game::new(3, "App 3")]
    );
}

#[test]
fn achievements_join_the_state_the_permission_and_the_shown_texts() {
    let stats = state(&[(1, 0b10)], vec![]);
    let rarity = Rarity {
        api_name: "a".into(),
        name: "First".into(),
        description: "Do it".into(),
        hidden: false,
        icon: String::new(),
        icon_locked: String::new(),
        global_percent: 12.5,
    };
    let all = achievements(&stats, &[rarity], "english");
    let names: Vec<_> = all.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["First", "The B", "The SERVER", "The TOP", "The C"]);
    assert_eq!(
        all[0].api_name, "A",
        "the schema's spelling is what unlocks"
    );
    assert_eq!(all[0].global_percent, Some(12.5));
    assert_eq!(all[1].unlocked, Some(Unlock { time: None }));
    assert!(all[2].protected && !all[2].can_unlock());
    assert!(all[3].can_unlock());
}

#[test]
fn an_error_says_its_causes_once() {
    let error = session::Error::Request {
        method: "liveness probe",
        source: NetworkError::EOF,
    };
    let text = chain(&error);
    assert!(text.starts_with("liveness probe failed: "), "{text}");
    let resume = session::Error::Resume(LoginError::RateLimited.into());
    assert_eq!(chain(&resume).matches("rate limited").count(), 1);
}

#[test]
fn a_token_steam_no_longer_takes_asks_to_sign_in_again() {
    let expired = session::Error::Resume(LoginError::InvalidCredentials.into());
    assert_eq!(session_error(expired), Error::NotSignedIn);
    let limited = session::Error::Resume(LoginError::RateLimited.into());
    assert!(matches!(session_error(limited), Error::Steam(_)));
}
