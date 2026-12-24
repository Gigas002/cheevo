//! Draws the sign-in from its [`LoginVm`]: the code in the middle of the screen.

use cheevo_tui_ui::tokens::theme;
use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Paragraph, Wrap};

use super::view_model::LoginVm;
use crate::widgets::chrome;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &LoginVm, frame: &mut Frame) {
    let area = chrome::render(&vm.chrome, frame);
    let lines: Vec<Line> = vm
        .code
        .iter()
        .map(|line| Line::raw(line.as_str()))
        .collect();
    let code = Text::from(lines);
    let (width, height) = (code.width(), code.height());
    // Part of a code can't be scanned.
    if width > usize::from(area.width) || height > usize::from(area.height) {
        let text = Paragraph::new(vm.no_room.as_str()).wrap(Wrap { trim: true });
        frame.render_widget(text, area);
        return;
    }
    let side = |cells| Constraint::Length(u16::try_from(cells).unwrap_or(u16::MAX));
    let middle = area.centered(side(width), side(height));
    frame.render_widget(Paragraph::new(code).style(theme::code()), middle);
}
