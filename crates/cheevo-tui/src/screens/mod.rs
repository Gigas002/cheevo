//! The screens and the way between them. [`Screens`] is what the loop drives: it hands keys to
//! the screen that shows, sends what that asks for to the worker, and gives the worker's
//! events to the screen they are for.

use std::time::Duration;

use cheevo_app::Error;
use cheevo_app::worker::{Event, Jobs, Request};
use cheevo_config::UnlockVia;
use cheevo_core::Game;
use cheevo_tui_ui::tokens::theme;
use ratatui::Frame;
use ratatui::layout::Margin;
use ratatui::text::Line;

use crate::ui::input::Key;
use crate::ui::{Flow, Screen};

pub mod achievements;
pub mod games;
pub mod login;
#[cfg(test)]
mod tests;

use achievements::Achievements;
use games::Games;
use login::Login;

/// What a key on a screen leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Nothing beyond the screen.
    None,
    /// Have the worker do this.
    Send(Request),
    /// Show this game's achievements.
    Open(Game),
    /// Go back to the library.
    Back,
    /// Stop.
    Quit,
}

/// Which screen shows.
#[derive(Debug, Clone, PartialEq)]
enum Showing {
    Login(Login),
    Games,
    Achievements(Achievements),
}

/// Every screen, and the worker they share.
pub struct Screens {
    jobs: Box<dyn Jobs>,
    showing: Showing,
    // Kept while a game shows, so going back finds the search and the cursor as they were.
    games: Games,
    via: UnlockVia,
    demo: bool,
    now: Duration,
}

impl Screens {
    /// Starts on the library when an account is signed in, else on the sign-in.
    pub fn new(jobs: Box<dyn Jobs>, signed_in: bool, via: UnlockVia) -> Self {
        let mut screens = Self {
            jobs,
            showing: Showing::Games,
            games: Games::default(),
            via,
            demo: false,
            now: Duration::ZERO,
        };
        if signed_in {
            screens.jobs.send(Request::Games);
        } else {
            screens.sign_in();
        }
        screens
    }

    /// Marks every screen as the demo's.
    pub fn demo(self) -> Self {
        Self { demo: true, ..self }
    }

    /// Draws the screen that shows.
    pub fn draw(&self, frame: &mut Frame) {
        match &self.showing {
            Showing::Login(login) => {
                login::view::draw(&login::view_model::build(login, self.now), frame);
            }
            Showing::Games => {
                games::view::draw(&games::view_model::build(&self.games, self.now), frame);
            }
            Showing::Achievements(a) => {
                achievements::view::draw(&achievements::view_model::build(a, self.now), frame);
            }
        }
        if self.demo {
            let top = frame.area().rows().next().unwrap_or_default();
            let mark = Line::styled(" demo ", theme::chosen()).right_aligned();
            frame.render_widget(mark, top.inner(Margin::new(1, 0)));
        }
    }

    fn sign_in(&mut self) {
        self.showing = Showing::Login(Login::default());
        self.jobs.send(Request::Login);
    }

    fn event(&mut self, event: Event) {
        let signed_out = matches!(
            event,
            Event::Games(Err(Error::NotSignedIn))
                | Event::Achievements(_, Err(Error::NotSignedIn))
                | Event::Unlock(_, Err(Error::NotSignedIn))
        );
        if signed_out {
            if !matches!(self.showing, Showing::Login(_)) {
                self.sign_in();
            }
            return;
        }
        match event {
            Event::Login(Ok(_)) => {
                self.showing = Showing::Games;
                self.games = Games::default();
                self.jobs.send(Request::Games);
            }
            Event::Login(Err(e)) => {
                if let Showing::Login(login) = &mut self.showing {
                    login.fail(&e);
                }
            }
            Event::Qr(event) => {
                if let Showing::Login(login) = &mut self.showing {
                    login.progress(event);
                }
            }
            Event::Games(result) => self.games.loaded(result),
            Event::Achievements(app_id, result) => {
                if let Some(screen) = self.game(app_id) {
                    screen.loaded(result);
                }
            }
            Event::Unlock(app_id, result) => {
                if let Some(screen) = self.game(app_id) {
                    screen.unlocked(result);
                }
            }
        }
    }

    /// The achievements screen, if it shows `app_id`: the user may have left it meanwhile.
    fn game(&mut self, app_id: u32) -> Option<&mut Achievements> {
        match &mut self.showing {
            Showing::Achievements(screen) if screen.game().app_id == app_id => Some(screen),
            _ => None,
        }
    }
}

impl Screen for Screens {
    fn update(&mut self, now: Duration) {
        self.now = now;
        while let Some(event) = self.jobs.poll() {
            self.event(event);
        }
    }

    fn key(&mut self, key: Key, _now: Duration) -> Flow {
        if key == Key::Interrupt {
            return Flow::Quit;
        }
        let action = match &mut self.showing {
            Showing::Login(login) => login.key(key),
            Showing::Games => self.games.key(key),
            Showing::Achievements(screen) => screen.key(key),
        };
        match action {
            Action::None => {}
            Action::Send(request) => self.jobs.send(request),
            Action::Open(game) => {
                self.jobs.send(Request::Achievements(game.app_id));
                self.showing = Showing::Achievements(Achievements::new(game, self.via));
            }
            Action::Back => self.showing = Showing::Games,
            Action::Quit => return Flow::Quit,
        }
        Flow::Continue
    }
}

/// Where a cursor in a list of `len` rows goes on `key`; `None` for keys that don't move it.
pub fn move_cursor(key: Key, cursor: usize, len: usize) -> Option<usize> {
    const PAGE: usize = 10;
    let to = match key {
        Key::Up => cursor.saturating_sub(1),
        Key::Down => cursor + 1,
        Key::PageUp => cursor.saturating_sub(PAGE),
        Key::PageDown => cursor + PAGE,
        Key::Home => 0,
        Key::End => len,
        _ => return None,
    };
    Some(to.min(len.saturating_sub(1)))
}
