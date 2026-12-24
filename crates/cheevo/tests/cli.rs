//! `cheevo` end to end: the real binary, with a cleared environment and a temporary HOME, so
//! it has no login, no keyring and nothing to ask Steam for.

use std::path::Path;
use std::process::{Command, Output, Stdio};

fn cheevo(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cheevo"))
        .env_clear()
        .env("HOME", home)
        .current_dir(home)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("cheevo runs")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn without_a_login_it_says_how_to_sign_in() {
    let home = tempfile::tempdir().unwrap();
    let output = cheevo(home.path(), &["games"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output),
        "error: not signed in to Steam; run `cheevo login`\n"
    );
    let output = cheevo(home.path(), &["logout"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Not signed in\n");
}

#[test]
fn a_bad_config_or_usage_exits_2() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join(".config/cheevo");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.toml"), "unlock_with = 1").unwrap();
    let output = cheevo(home.path(), &["games"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("unlock_with"), "{output:?}");
    // The broken file isn't read when told so.
    let output = cheevo(home.path(), &["games", "--no-config"]);
    assert_eq!(output.status.code(), Some(1));
    let output = cheevo(home.path(), &["unlock", "480"]);
    assert_eq!(output.status.code(), Some(2));
}

/// The hidden mode the Steam client's library runs in answers on its own line.
#[test]
fn the_steamclient_worker_answers_instead_of_the_command_line() {
    let home = tempfile::tempdir().unwrap();
    let output = cheevo(home.path(), &["--steamclient-worker", "480"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("cheevo-steamclient: error: "), "{text}");
}
