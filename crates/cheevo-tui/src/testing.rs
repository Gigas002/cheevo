//! What the unit tests share: fakes for the ports (docs/ARCHITECTURE.md §7.7), and the screen
//! as text.

use std::collections::VecDeque;
use std::io;
use std::time::Duration;

use cheevo_app::ManualClock;
use ratatui::backend::TestBackend;
use ratatui::{Frame, Terminal};

use crate::ui::input::{Events, Key};

/// One step of a script.
#[derive(Debug, Clone, Copy)]
pub enum Step {
    /// A key comes.
    Key(Key),
    /// No key comes: the clock moves on by the wait's timeout.
    Wait,
}

/// Keys from a script, moving a [`ManualClock`] when the loop waits.
pub struct Scripted<'a> {
    steps: VecDeque<Step>,
    clock: &'a ManualClock,
}

impl<'a> Scripted<'a> {
    /// Plays `steps` in order, against `clock`.
    pub fn new(clock: &'a ManualClock, steps: impl IntoIterator<Item = Step>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
        }
    }
}

impl Events for Scripted<'_> {
    /// The next step; once the script has ended, an error, so a screen that never quits
    /// fails its test instead of hanging it.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Key>> {
        match self.steps.pop_front() {
            Some(Step::Key(key)) => Ok(Some(key)),
            Some(Step::Wait) => {
                self.clock.advance(timeout);
                Ok(None)
            }
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the script ended before the screen quit",
            )),
        }
    }
}

/// What `render` draws on a terminal of this size, one line per row.
pub fn draw(width: u16, height: u16, render: impl FnOnce(&mut Frame)) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    let buffer = terminal.draw(render).unwrap().buffer.clone();
    let row = |y| (0..width).map(move |x| (x, y));
    (0..height)
        .map(|y| row(y).map(|at| buffer[at].symbol()).collect::<String>() + "\n")
        .collect()
}
