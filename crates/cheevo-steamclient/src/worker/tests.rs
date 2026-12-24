use super::*;

/// A program that says `script`'s output, and what it was given.
fn answer(script: &str) -> (Result<(), Error>, String) {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("program");
    let told = dir.path().join("told");
    let text = format!(
        "#!/bin/sh\necho \"$1 $2 $SteamAppId\" > '{0}'\ncat >> '{0}'\n{script}\n",
        told.display()
    );
    // Written by another process: a child another test starts meanwhile would inherit a
    // file open for writing here, and the program couldn't be run ("text file busy").
    let mut writer = Command::new("sh")
        .args(["-c", "cat > \"$0\" && chmod 755 \"$0\""])
        .arg(&program)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = writer.stdin.take().unwrap();
    stdin.write_all(text.as_bytes()).unwrap();
    drop(stdin);
    assert!(writer.wait().unwrap().success());
    let names = ["A".to_owned(), "B C".to_owned()];
    let result = unlock_with(&program, Path::new("/steam/lib.so"), 480, 7, &names);
    (result, std::fs::read_to_string(told).unwrap_or_default())
}

#[test]
fn the_child_gets_the_app_the_library_the_account_and_the_names() {
    let (result, told) = answer("echo noise; echo 'cheevo-steamclient: ok'; echo more");
    result.unwrap();
    assert_eq!(
        told,
        "--steamclient-worker 480 480\n/steam/lib.so\n7\nA\nB C"
    );
}

#[test]
fn its_answer_or_its_silence_is_the_error() {
    let (result, _) = answer("echo 'cheevo-steamclient: error: the Steam client is offline'");
    assert_eq!(
        result.unwrap_err().to_string(),
        "the Steam client is offline"
    );
    let (result, _) = answer("kill -9 $$");
    let error = result.unwrap_err().to_string();
    assert!(error.contains("without an answer (signal: 9"), "{error}");
}

#[test]
fn a_line_break_in_a_name_never_reaches_the_child() {
    let names = ["A\nB".to_owned()];
    let error = input(Path::new("/lib.so"), 7, &names).unwrap_err();
    assert!(matches!(error, Error::Achievement(_)), "{error}");
}

#[test]
fn a_library_that_isnt_one_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("steamclient.so");
    std::fs::write(&library, "not a library").unwrap();
    let text = input(&library, 7, &["A".to_owned()]).unwrap();
    let error = work(Some("480"), &mut text.as_bytes()).unwrap_err();
    assert!(matches!(error, Error::Load { .. }), "{error}");
    assert!(error.to_string().contains("steamclient.so"), "{error}");
    assert!(work(None, &mut &b""[..]).is_err());
}
