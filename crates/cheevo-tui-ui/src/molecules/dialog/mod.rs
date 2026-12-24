//! A question over the screen: a bordered box in its middle, with lines of text and the keys
//! that answer it.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Widget};

use crate::atoms::hint::Hint;
use crate::molecules::hints::Hints;
use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// Its title.
    pub title: String,
    /// Its text. When there is no room for all of it, the last line that fits says how much
    /// is missing.
    pub lines: Vec<String>,
    /// What the keys do.
    pub hints: Vec<Hint>,
}

/// The widest a dialog gets.
const WIDTH: u16 = 72;

impl Widget for &Dialog {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // The border, the text, a blank line, the hints.
        let height = u16::try_from(self.lines.len()).unwrap_or(u16::MAX);
        let height = height.saturating_add(4).min(area.height);
        let width = WIDTH.min(area.width);
        let area = area.centered(Constraint::Length(width), Constraint::Length(height));
        Clear.render(area, buf);
        let block = Block::bordered()
            .border_style(theme::chosen())
            .title(Span::styled(format!(" {} ", self.title), theme::title()));
        let inside = block.inner(area);
        block.render(area, buf);

        let room = usize::from(inside.height.saturating_sub(2));
        let missing = self.lines.len().saturating_sub(room);
        for (index, (line, y)) in self.lines.iter().zip(inside.top()..).take(room).enumerate() {
            let row = Rect {
                y,
                height: 1,
                ..inside
            };
            if missing > 0 && index + 1 == room {
                Line::styled(format!("… and {} more", missing + 1), theme::dim()).render(row, buf);
            } else {
                Line::raw(line).render(row, buf);
            }
        }
        if inside.height > 0 {
            let y = inside.bottom() - 1;
            Hints::new(&self.hints).render(
                Rect {
                    y,
                    height: 1,
                    ..inside
                },
                buf,
            );
        }
    }
}
