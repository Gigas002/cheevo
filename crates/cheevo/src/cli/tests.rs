use super::*;
use clap::CommandFactory;

fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from([&["cheevo"], args].concat())
}

#[test]
fn the_definition_is_sound() {
    Cli::command().debug_assert();
}

#[test]
fn unlocking_takes_names_or_all_never_both_or_neither() {
    assert!(parse(&["unlock", "480"]).is_err());
    assert!(parse(&["unlock", "480", "A", "--all"]).is_err());
    let cli = parse(&["unlock", "480", "A", "B", "-y", "--via", "steamclient"]).unwrap();
    assert_eq!(cli.overrides().unlock_via, Some(UnlockVia::SteamClient));
    let names = vec!["A".into(), "B".into()];
    let expected = Command::Unlock {
        app_id: 480,
        names,
        all: false,
        yes: true,
    };
    assert_eq!(cli.command, expected);
    assert!(parse(&["games", "--via", "magic"]).is_err());
}
