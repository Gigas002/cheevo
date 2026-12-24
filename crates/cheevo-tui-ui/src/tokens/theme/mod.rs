//! Colours and styles. Every widget takes its look from here, so the palette changes in
//! one place. Only the 16 basic colours, which every terminal has.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// Titles of panels and screens.
pub fn title() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

/// Text that matters less: hints that can't be used now, labels.
pub fn dim() -> Style {
    Style::new().fg(Color::DarkGray)
}

/// A key in the hints line.
pub fn key() -> Style {
    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
}

/// A bar's filled part.
pub fn bar() -> Style {
    Style::new().fg(Color::Gray)
}

/// Borders of panels and dialogs.
pub fn border() -> Style {
    Style::new().fg(Color::DarkGray)
}

/// Something done: an unlocked achievement.
pub fn done() -> Style {
    Style::new().fg(Color::Green)
}

/// Something chosen for what comes next.
pub fn chosen() -> Style {
    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
}

/// A failure, or something that can't be done.
pub fn error() -> Style {
    Style::new().fg(Color::Red)
}

/// The row the cursor is on.
pub fn cursor() -> Style {
    Style::new().add_modifier(Modifier::REVERSED)
}

/// A QR code: black on white whatever the terminal's own colours are, or it can't be scanned.
pub fn code() -> Style {
    Style::new().fg(Color::Black).bg(Color::White)
}
