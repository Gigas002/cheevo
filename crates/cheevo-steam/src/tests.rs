use super::*;
use gaki_steam_session::{Memory, SessionState};

fn network(dir: &std::path::Path) -> Network {
    let paths = Paths {
        state: dir.join("state"),
        cache: dir.join("cache"),
        home: Some(dir.into()),
    };
    Network::with_secrets(paths, Settings::default(), Arc::new(Memory::default())).unwrap()
}

/// Nothing here may reach Steam: without a session there is nobody to ask for.
#[test]
fn without_a_session_every_request_asks_to_sign_in() {
    let dir = tempfile::tempdir().unwrap();
    let mut steam = network(dir.path());
    assert_eq!(steam.account(), None);
    assert_eq!(steam.games(), Err(Error::NotSignedIn));
    assert_eq!(steam.achievements(480), Err(Error::NotSignedIn));
    assert_eq!(steam.unlock(480, &["A".into()]), Err(Error::NotSignedIn));
    steam.settings.unlock_via = UnlockVia::SteamClient;
    assert_eq!(steam.unlock(480, &["A".into()]), Err(Error::NotSignedIn));
    assert_eq!(steam.logout(), Ok(None));
}

#[test]
fn signing_out_forgets_the_session_even_when_it_cannot_be_revoked() {
    let dir = tempfile::tempdir().unwrap();
    let mut steam = network(dir.path());
    let session = SessionState {
        account_name: Some("me".into()),
        steam_id: Some(7),
        refresh_token: Some("not a token".into()),
        ..SessionState::default()
    };
    steam.runtime.block_on(steam.store.save(&session)).unwrap();
    assert_eq!(steam.account(), Some("me".into()));
    let reason = steam.logout().unwrap().unwrap();
    assert!(reason.contains("not a valid refresh token"), "{reason}");
    assert_eq!(steam.account(), None);
}
