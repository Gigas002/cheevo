//! The account's games, and finding one among them.

#[cfg(test)]
mod tests;

/// A game in the account's library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// Steam's app ID.
    pub app_id: u32,
    /// Its name.
    pub name: String,
}

impl Game {
    /// A game; one Steam gives no name is called by its app ID.
    pub fn new(app_id: u32, name: &str) -> Self {
        let name = crate::printable(name);
        let name = match name.trim() {
            "" => format!("App {app_id}"),
            _ => name,
        };
        Self { app_id, name }
    }
}

/// The games matching `query`, in their order: every word of it is in the name, in any case,
/// or it is the app ID. An empty query matches all.
pub fn search<'a>(games: &'a [Game], query: &str) -> Vec<&'a Game> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    games
        .iter()
        .filter(|game| {
            let name = game.name.to_lowercase();
            words.iter().all(|word| name.contains(word.as_str()))
                || query.trim() == game.app_id.to_string()
        })
        .collect()
}
