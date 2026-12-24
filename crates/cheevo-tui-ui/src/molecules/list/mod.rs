//! A list that scrolls with its cursor. Each row is a mark, a text with a dimmer note after
//! it, and a short text at the right edge:
//!
//! ```text
//! [x] Winner  Win once                    12.5%
//! ```

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;
use ratatui::widgets::Widget;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// How a row stands out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// As any other.
    #[default]
    Plain,
    /// Done.
    Done,
    /// Chosen for what comes next.
    Chosen,
    /// Can't be used.
    Disabled,
}

impl Tone {
    fn style(self) -> Style {
        match self {
            Self::Plain => Style::new(),
            Self::Done => theme::done(),
            Self::Chosen => theme::chosen(),
            Self::Disabled => theme::dim(),
        }
    }
}

/// One row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// Before the text; empty for none.
    pub mark: String,
    /// The text.
    pub text: String,
    /// After the text, dimmer.
    pub note: String,
    /// At the right edge.
    pub right: String,
    /// How it stands out.
    pub tone: Tone,
}

/// The rows, and the one the cursor is on.
#[derive(Debug, Clone, Copy)]
pub struct List<'a> {
    rows: &'a [Row],
    cursor: usize,
}

impl<'a> List<'a> {
    /// A list of `rows` with the cursor on row `cursor`.
    pub fn new(rows: &'a [Row], cursor: usize) -> Self {
        Self { rows, cursor }
    }

    /// The first row shown in a list `height` rows high: the cursor's stays in the middle,
    /// except near the ends.
    pub fn first(&self, height: usize) -> usize {
        self.cursor
            .saturating_sub(height / 2)
            .min(self.rows.len().saturating_sub(height))
    }
}

impl Widget for List<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let first = self.first(usize::from(area.height));
        for ((index, row), y) in self
            .rows
            .iter()
            .enumerate()
            .skip(first)
            .zip(area.top()..area.bottom())
        {
            render_row(
                row,
                Rect {
                    y,
                    height: 1,
                    ..area
                },
                buf,
            );
            if index == self.cursor {
                buf.set_style(
                    Rect {
                        y,
                        height: 1,
                        ..area
                    },
                    theme::cursor(),
                );
            }
        }
    }
}

fn render_row(row: &Row, area: Rect, buf: &mut Buffer) {
    let right = u16::try_from(Span::raw(&row.right).width()).unwrap_or(u16::MAX);
    // The text gives way, not the right edge, which would only be cut to nonsense.
    let end = if right > 0 && right + 1 < area.width {
        let x = area.right() - right;
        buf.set_string(x, area.y, &row.right, theme::dim());
        x - 1
    } else {
        area.right()
    };
    let mut x = area.x;
    let parts = [
        (row.mark.as_str(), row.tone.style(), 1),
        (row.text.as_str(), row.tone.style(), 2),
        (row.note.as_str(), theme::dim(), 0),
    ];
    for (text, style, gap) in parts {
        if text.is_empty() || x >= end {
            continue;
        }
        x = buf
            .set_stringn(x, area.y, text, usize::from(end - x), style)
            .0
            .saturating_add(gap);
    }
}
