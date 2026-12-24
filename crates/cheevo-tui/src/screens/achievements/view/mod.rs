//! Draws the achievements from their [`AchievementsVm`]: the progress, the list, and the
//! question over them.

use cheevo_tui_ui::molecules::list::List;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use super::view_model::AchievementsVm;
use crate::widgets::chrome;

/// Draws `vm` over the whole frame.
pub fn draw(vm: &AchievementsVm, frame: &mut Frame) {
    let area = chrome::render(&vm.chrome, frame);
    let [progress, list] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);
    frame.render_widget(&vm.progress, progress);
    frame.render_widget(List::new(&vm.rows, vm.cursor), list);
    if let Some(dialog) = &vm.review {
        frame.render_widget(dialog, frame.area());
    }
}
