use super::*;

fn install(dir: &Path) -> PathBuf {
    let library = dir.join(LIBRARY);
    std::fs::create_dir_all(library.parent().unwrap()).unwrap();
    std::fs::write(&library, "").unwrap();
    library
}

#[test]
fn finds_steam_in_the_usual_places_or_only_where_told() {
    let home = tempfile::tempdir().unwrap();
    let error = find_library(None, Some(home.path())).unwrap_err();
    assert!(error.to_string().contains(".local/share/Steam"), "{error}");

    let usual = install(&home.path().join(".steam/root"));
    assert_eq!(find_library(None, Some(home.path())).unwrap(), usual);

    let other = home.path().join("games/Steam");
    let error = find_library(Some(&other), Some(home.path())).unwrap_err();
    assert!(error.to_string().contains("games/Steam"), "{error}");
    let told = install(&other);
    assert_eq!(find_library(Some(&other), Some(home.path())).unwrap(), told);
}
