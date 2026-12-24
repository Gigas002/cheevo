//! The way between the screens, against a worker played by hand.

use super::*;
use cheevo_app::{Outcome, QrEvent};
use cheevo_core::{Achievement, Selection};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::testing::draw;

#[derive(Default)]
struct Script {
    sent: Vec<Request>,
    events: VecDeque<Event>,
}

struct Played(Rc<RefCell<Script>>);

impl Jobs for Played {
    fn send(&mut self, request: Request) {
        self.0.borrow_mut().sent.push(request);
    }
    fn poll(&mut self) -> Option<Event> {
        self.0.borrow_mut().events.pop_front()
    }
}

struct Test {
    script: Rc<RefCell<Script>>,
    screens: Screens,
}

impl Test {
    fn new(signed_in: bool) -> Self {
        let script = Rc::new(RefCell::new(Script::default()));
        let jobs = Box::new(Played(Rc::clone(&script)));
        let screens = Screens::new(jobs, signed_in, UnlockVia::Network);
        Self { script, screens }
    }
    /// What was sent since the last call.
    fn sent(&self) -> Vec<Request> {
        std::mem::take(&mut self.script.borrow_mut().sent)
    }
    fn event(&mut self, event: Event) {
        self.script.borrow_mut().events.push_back(event);
        self.screens.update(Duration::ZERO);
    }
    fn key(&mut self, key: Key) -> Flow {
        self.screens.key(key, Duration::ZERO)
    }
    fn shown(&self) -> String {
        draw(70, 24, |frame| self.screens.draw(frame))
    }
}

fn portal() -> Game {
    Game::new(620, "Portal 2")
}

#[test]
fn from_signing_in_to_an_unlocked_achievement() {
    let mut test = Test::new(false);
    assert_eq!(test.sent(), [Request::Login]);
    test.event(Event::Qr(QrEvent::Code("https://s.team/q/1/2".into())));
    assert!(test.shown().contains('█'));
    test.event(Event::Login(Ok("me".into())));
    assert_eq!(test.sent(), [Request::Games]);
    test.event(Event::Games(Ok(vec![portal()])));
    test.key(Key::Enter);
    assert_eq!(test.sent(), [Request::Achievements(620)]);
    let achievement = Achievement {
        api_name: "A".into(),
        name: "First".into(),
        ..Achievement::default()
    };
    test.event(Event::Achievements(620, Ok(vec![achievement])));
    for key in [Key::Char(' '), Key::Char('u'), Key::Char('y')] {
        test.key(key);
    }
    let selection = Selection::Named(vec!["A".into()]);
    assert_eq!(test.sent(), [Request::Unlock(620, selection)]);
    test.event(Event::Unlock(
        620,
        Ok(Outcome {
            unlocked: vec!["A".into()],
            ..Outcome::default()
        }),
    ));
    assert!(test.shown().contains("Unlocked 1"));
    test.key(Key::Esc);
    assert!(test.shown().contains("Portal 2"), "back in the library");
    assert_eq!(test.key(Key::Char('q')), Flow::Quit);
}

#[test]
fn an_expired_session_leads_to_the_sign_in_once() {
    let mut test = Test::new(true);
    assert_eq!(test.sent(), [Request::Games]);
    test.event(Event::Games(Err(Error::NotSignedIn)));
    test.event(Event::Games(Err(Error::NotSignedIn)));
    assert_eq!(test.sent(), [Request::Login]);
    assert!(test.shown().contains("sign in to Steam"));
}

#[test]
fn an_answer_for_a_game_left_meanwhile_is_dropped() {
    let mut test = Test::new(true);
    test.event(Event::Games(Ok(vec![portal(), Game::new(400, "Portal")])));
    test.key(Key::Enter);
    test.event(Event::Achievements(400, Err(Error::Steam("wrong".into()))));
    let text = test.shown();
    assert!(
        text.contains("Loading") && !text.contains("wrong"),
        "{text}"
    );
}

#[test]
fn ctrl_c_quits_from_anywhere() {
    for signed_in in [true, false] {
        assert_eq!(Test::new(signed_in).key(Key::Interrupt), Flow::Quit);
    }
}

#[test]
fn the_cursor_stays_in_the_list() {
    assert_eq!(move_cursor(Key::Up, 0, 3), Some(0));
    assert_eq!(move_cursor(Key::PageDown, 0, 3), Some(2));
    assert_eq!(move_cursor(Key::End, 0, 0), Some(0));
    assert_eq!(move_cursor(Key::Home, 2, 3), Some(0));
    assert_eq!(move_cursor(Key::Char('x'), 1, 3), None);
}

#[test]
fn the_demo_says_so_on_every_screen() {
    let mut test = Test::new(true);
    assert!(!test.shown().contains(" demo "));
    test.screens = test.screens.demo();
    let first = |shown: String| shown.lines().next().unwrap().to_owned();
    assert!(first(test.shown()).ends_with(" demo ┐"));
    test.event(Event::Games(Ok(vec![portal()])));
    test.key(Key::Enter);
    let line = first(test.shown());
    assert!(
        line.contains(" Portal 2 ") && line.ends_with(" demo ┐"),
        "{line}"
    );
}
