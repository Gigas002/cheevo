use super::*;
use cheevo_app::steam::FakeSteam;
use cheevo_core::{Game, Unlock};

/// A user who gives one answer; `None` is no terminal.
struct User(Option<bool>, Vec<String>);

impl Ask for User {
    fn interactive(&self) -> bool {
        self.0.is_some()
    }
    fn confirm(&mut self, question: &str) -> io::Result<bool> {
        self.1.push(question.into());
        Ok(self.0.unwrap())
    }
    fn password(&mut self, _: &str) -> io::Result<String> {
        Ok("secret".into())
    }
}

fn steam() -> FakeSteam {
    let named = |api: &str, name: &str| Achievement {
        api_name: api.into(),
        name: name.into(),
        ..Achievement::default()
    };
    FakeSteam {
        account: Some("me".into()),
        games: vec![Game::new(620, "Portal 2"), Game::new(480, "Spacewar")],
        achievements: vec![
            Achievement {
                description: "Win once".into(),
                global_percent: Some(12.5),
                ..named("WIN", "Winner")
            },
            Achievement {
                unlocked: Some(Unlock {
                    time: Some(1_700_000_000),
                }),
                ..named("DONE", "Done")
            },
            Achievement {
                protected: true,
                ..named("SRV", "Server")
            },
        ],
        ..FakeSteam::default()
    }
}

fn output(
    steam: &mut FakeSteam,
    user: &mut User,
    command: &Command,
) -> (Result<(), Error>, String) {
    let mut out = Vec::new();
    let result = run(command, steam, user, &mut out);
    (result, String::from_utf8(out).unwrap())
}

fn unlock_command(names: &[&str], yes: bool) -> Command {
    Command::Unlock {
        app_id: 480,
        names: names.iter().map(ToString::to_string).collect(),
        all: names.is_empty(),
        yes,
    }
}

#[test]
fn lists_games_and_achievements() {
    let user = &mut User(None, vec![]);
    let query = vec!["portal".into()];
    let (_, out) = output(&mut steam(), user, &Command::Games { query });
    assert_eq!(out, "     620  Portal 2\n");
    let command = Command::Achievements {
        app_id: 480,
        locked: false,
    };
    let (_, out) = output(&mut steam(), user, &command);
    assert_eq!(
        out,
        "[ ] WIN    12.5%  Winner: Win once\n\
         [x] DONE       -  Done (2023-11-14)\n\
         [!] SRV        -  Server\n\
         1 of 3 unlocked\n"
    );
    let command = Command::Achievements {
        app_id: 480,
        locked: true,
    };
    assert!(!output(&mut steam(), user, &command).1.contains("DONE"));
}

#[test]
fn unlocks_only_after_a_yes() {
    let mut steam = steam();
    let mut user = User(Some(false), vec![]);
    let (result, out) = output(&mut steam, &mut user, &unlock_command(&["WIN"], false));
    result.unwrap();
    assert_eq!(out, "Nothing unlocked\n");
    assert_eq!(user.1, ["Unlock 1 in 480: WIN?"]);
    assert!(steam.sent.is_empty());

    user.0 = Some(true);
    let (_, out) = output(
        &mut steam,
        &mut user,
        &unlock_command(&["WIN", "DONE"], false),
    );
    assert_eq!(out, "already unlocked  DONE\nunlocked          WIN\n");
    assert_eq!(steam.sent, ["WIN"]);
}

#[test]
fn without_a_terminal_it_unlocks_only_with_yes() {
    let mut steam = steam();
    let mut user = User(None, vec![]);
    let (result, _) = output(&mut steam, &mut user, &unlock_command(&[], false));
    let error = result.unwrap_err();
    assert!(error.to_string().contains("--yes"), "{error}");
    assert_eq!(error.exit_code(), 2);
    assert!(steam.sent.is_empty());
    let (result, out) = output(&mut steam, &mut user, &unlock_command(&[], true));
    result.unwrap();
    assert_eq!(out, "unlocked          WIN\n");
    let (_, out) = output(&mut steam, &mut user, &unlock_command(&[], true));
    assert_eq!(out, "Nothing to unlock\n");
}

#[test]
fn what_steam_or_the_plan_refuses_is_a_failure() {
    let mut steam = steam();
    steam.ignored = vec!["WIN".into()];
    let mut user = User(None, vec![]);
    let (result, _) = output(&mut steam, &mut user, &unlock_command(&["WIN"], true));
    assert_eq!(result.unwrap_err().to_string(), "Steam didn't unlock WIN");
    let (result, _) = output(&mut steam, &mut user, &unlock_command(&["SRV"], true));
    assert!(result.unwrap_err().to_string().contains("protected"));
}

#[test]
fn signs_in_by_qr_or_password_and_out() {
    let mut steam = steam();
    let mut user = User(Some(true), vec![]);
    let (_, out) = output(&mut steam, &mut user, &Command::Login { user: None });
    assert!(
        out.contains("https://s.team/q/1/2") && out.contains('█'),
        "{out}"
    );
    assert!(out.ends_with("Signed in as scanned\n"), "{out}");
    let user_name = Some("bob".to_owned());
    let (_, out) = output(&mut steam, &mut user, &Command::Login { user: user_name });
    assert_eq!(out, "Signed in as bob\n");
    assert_eq!(
        output(&mut steam, &mut user, &Command::Logout).1,
        "Signed out bob\n"
    );
    assert_eq!(
        output(&mut steam, &mut user, &Command::Logout).1,
        "Not signed in\n"
    );
}

#[test]
fn a_closed_output_is_no_error() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let command = Command::Games { query: vec![] };
    run(&command, &mut steam(), &mut User(None, vec![]), &mut Closed).unwrap();
}
