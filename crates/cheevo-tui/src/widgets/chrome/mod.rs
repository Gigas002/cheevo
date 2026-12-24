//! What every screen has around its content: the border and title, a status line, the hints.

use std::time::Duration;

use cheevo_tui_ui::atoms::hint::Hint;
use cheevo_tui_ui::molecules::hints::Hints;
use cheevo_tui_ui::tokens::theme;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

#[cfg(test)]
mod tests;

/// The line above the hints.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Status {
    /// Nothing to say.
    #[default]
    None,
    /// Something is going on.
    Busy(String),
    /// How something went.
    Info(String),
    /// Something failed.
    Error(String),
}

impl Status {
    /// `what` going on at `now`, with a spinner that turns with the time.
    pub fn busy(what: &str, now: Duration) -> Self {
        const FRAMES: [char; 4] = ['|', '/', '-', '\\'];
        let frame = usize::try_from(now.as_millis() / 150 % 4).unwrap_or(0);
        Self::Busy(format!("{} {what}", FRAMES[frame]))
    }
}

/// The chrome's content.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    /// The screen's title.
    pub title: String,
    /// The status line.
    pub status: Status,
    /// What the keys do.
    pub hints: Vec<Hint>,
}

/// Draws the chrome over the whole frame and returns the area left for the content.
pub fn render(props: &Props, frame: &mut Frame) -> Rect {
    let block = Block::bordered()
        .border_style(theme::border())
        .title(Span::styled(format!(" {} ", props.title), theme::title()));
    let inside = block.inner(frame.area());
    frame.render_widget(block, frame.area());
    let (text, style) = match &props.status {
        Status::None => ("", theme::dim()),
        Status::Busy(text) => (text.as_str(), theme::dim()),
        Status::Info(text) => (text.as_str(), theme::done()),
        Status::Error(text) => (text.as_str(), theme::error()),
    };
    // An error can be long, and its end is often what says why.
    let width = usize::from(inside.width.max(1));
    let rows = Span::raw(text).width().div_ceil(width).clamp(1, 3);
    let [content, status, hints] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(u16::try_from(rows).unwrap_or(1)),
        Constraint::Length(1),
    ])
    .areas(inside);
    let status_text = Paragraph::new(Line::styled(text, style)).wrap(Wrap { trim: true });
    frame.render_widget(status_text, status);
    frame.render_widget(Hints::new(&props.hints), hints);
    content
}
