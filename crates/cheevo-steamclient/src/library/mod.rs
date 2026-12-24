//! Finding `steamclient.so`.

use std::path::{Path, PathBuf};

use crate::Error;

#[cfg(test)]
mod tests;

const LIBRARY: &str = "linux64/steamclient.so";

/// Where Steam installs itself under a home directory. The Flatpak and Snap ones are left out:
/// their client runs in a sandbox a process outside can't talk to.
const PLACES: [&str; 4] = [
    ".local/share/Steam",
    ".steam/steam",
    ".steam/root",
    ".steam/debian-installation",
];

/// The library of the Steam installed in `steam_dir`, or, without one, in the usual places
/// under `home`.
///
/// # Errors
///
/// [`Error::NoLibrary`], with the places looked in.
pub fn find_library(steam_dir: Option<&Path>, home: Option<&Path>) -> Result<PathBuf, Error> {
    let places: Vec<PathBuf> = match (steam_dir, home) {
        (Some(dir), _) => vec![dir.to_path_buf()],
        (None, Some(home)) => PLACES.iter().map(|place| home.join(place)).collect(),
        (None, None) => Vec::new(),
    };
    places
        .iter()
        .map(|place| place.join(LIBRARY))
        .find(|library| library.is_file())
        .ok_or(Error::NoLibrary(places))
}
