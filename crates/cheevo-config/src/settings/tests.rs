use super::*;

#[test]
fn a_flag_beats_a_key_beats_the_default() {
    let file = FileConfig {
        unlock_via: Some(UnlockVia::SteamClient),
        steam_dir: Some("/file".into()),
    };
    let flags = Overrides {
        unlock_via: Some(UnlockVia::Network),
        steam_dir: None,
    };
    let settings = Settings::resolve(flags, file.clone());
    assert_eq!(settings.unlock_via, UnlockVia::Network);
    assert_eq!(settings.steam_dir, Some("/file".into()));
    let settings = Settings::resolve(Overrides::default(), file);
    assert_eq!(settings.unlock_via, UnlockVia::SteamClient);
}

/// The example shows every key at its default; one without a default is commented out.
#[test]
fn the_example_config_is_the_defaults() {
    let text = include_str!("../../../../examples/config.toml");
    let file: FileConfig = toml::from_str(text).unwrap();
    assert_eq!(file.unlock_via, Some(UnlockVia::default()));
    assert_eq!(
        Settings::resolve(Overrides::default(), file),
        Settings::default()
    );
    let every = text.replace("# steam_dir", "steam_dir");
    let file: FileConfig = toml::from_str(&every).unwrap();
    assert!(file.steam_dir.is_some());
}

#[test]
fn the_flag_reads_what_the_config_does() {
    assert_eq!("network".parse(), Ok(UnlockVia::Network));
    assert_eq!("steamclient".parse(), Ok(UnlockVia::SteamClient));
    assert!("Network".parse::<UnlockVia>().is_err());
}
