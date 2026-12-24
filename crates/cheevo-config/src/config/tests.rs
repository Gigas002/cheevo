use super::*;

#[test]
fn a_missing_default_is_empty_but_a_missing_named_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    assert_eq!(load(None, Some(&path)).unwrap(), FileConfig::default());
    assert_eq!(load(None, None).unwrap(), FileConfig::default());
    let error = load(Some(&path), None).unwrap_err().to_string();
    assert!(error.contains("config.toml"), "{error}");
}

#[test]
fn a_typo_or_a_wrong_value_names_the_file_and_the_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    for (text, part) in [
        ("unlock_with = \"network\"", "unlock_with"),
        ("unlock_via = \"magic\"", "magic"),
    ] {
        std::fs::write(&path, text).unwrap();
        let error = load(None, Some(&path)).unwrap_err().to_string();
        assert!(
            error.contains("config.toml") && error.contains(part),
            "{error}"
        );
    }
}
