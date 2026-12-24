//! Runs the use cases on a thread of their own, so an interactive frontend never waits for
//! Steam: it sends a [`Request`] and later polls the [`Event`]s that answer it.

use std::sync::mpsc::{Receiver, Sender, channel};

use cheevo_core::{Achievement, Game, Selection};

use crate::{Error, Outcome, QrEvent, Steam};

#[cfg(test)]
mod tests;

/// Something to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Sign in by QR code.
    Login,
    /// List the library.
    Games,
    /// Read a game's achievements.
    Achievements(u32),
    /// Unlock a selection in a game.
    Unlock(u32, Selection),
}

/// What a request came to.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A step of the sign-in.
    Qr(QrEvent),
    /// The sign-in's end: the account's name.
    Login(Result<String, Error>),
    /// The library.
    Games(Result<Vec<Game>, Error>),
    /// A game's achievements.
    Achievements(u32, Result<Vec<Achievement>, Error>),
    /// What was unlocked in a game.
    Unlock(u32, Result<Outcome, Error>),
}

/// Where a frontend sends requests and gets events: the [`Worker`], or a fake.
pub trait Jobs {
    /// Queues a request.
    fn send(&mut self, request: Request);
    /// The next event, if one is there. Never waits.
    fn poll(&mut self) -> Option<Event>;
}

/// The thread. Dropping this doesn't wait for a request that is running.
#[derive(Debug)]
pub struct Worker {
    requests: Sender<Request>,
    events: Receiver<Event>,
}

impl Worker {
    /// Starts the thread, with `steam` moved onto it.
    pub fn start(mut steam: Box<dyn Steam>) -> Self {
        let (requests, inbox) = channel();
        let (outbox, events) = channel();
        std::thread::spawn(move || {
            for request in inbox {
                let event = run(&mut *steam, request, &outbox);
                if outbox.send(event).is_err() {
                    break;
                }
            }
        });
        Self { requests, events }
    }
}

impl Jobs for Worker {
    fn send(&mut self, request: Request) {
        // The thread ends only when this is dropped, or by a panic it has reported.
        let _ = self.requests.send(request);
    }

    fn poll(&mut self) -> Option<Event> {
        self.events.try_recv().ok()
    }
}

fn run(steam: &mut dyn Steam, request: Request, events: &Sender<Event>) -> Event {
    match request {
        Request::Login => Event::Login(steam.login_qr(&mut |event| {
            let _ = events.send(Event::Qr(event));
        })),
        Request::Games => Event::Games(crate::library(steam)),
        Request::Achievements(app_id) => Event::Achievements(app_id, steam.achievements(app_id)),
        Request::Unlock(app_id, selection) => {
            Event::Unlock(app_id, crate::unlock(steam, app_id, &selection))
        }
    }
}
