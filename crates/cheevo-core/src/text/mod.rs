//! Text from Steam, made safe to show.

#[cfg(test)]
mod tests;

/// `text` with control characters as spaces: names are written by game developers, and an
/// escape sequence in one must not reach the terminal.
pub fn printable(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
