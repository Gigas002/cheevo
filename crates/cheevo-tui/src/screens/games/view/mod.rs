//! Draws the library from its [`GamesVm`]: the search line, if any, over the list.

use cheevo_tui_ui::molecules::list::List;
use cheevo_tui_ui::tokens::theme;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;

use super::view_model::GamesVm;
use crate::widgets::chrome;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &GamesVm, frame: &mut Frame) {
    let area = chrome::render(&vm.chrome, frame);
    let search = u16::from(vm.search.is_some());
    let [top, list] =
        Layout::vertical([Constraint::Length(search), Constraint::Min(0)]).areas(area);
    if let Some(text) = &vm.search {
        frame.render_widget(Line::styled(text.as_str(), theme::key()), top);
    }
    frame.render_widget(List::new(&vm.rows, vm.cursor), list);
}
