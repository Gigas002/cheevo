use super::*;
use crate::steam::FakeSteam;
use std::time::Duration;

#[test]
fn requests_are_answered_in_order() {
    let steam = FakeSteam {
        games: vec![Game::new(1, "One")],
        ..FakeSteam::default()
    };
    let mut worker = Worker::start(Box::new(steam));
    worker.send(Request::Games);
    worker.send(Request::Login);
    worker.send(Request::Games);
    worker.send(Request::Unlock(1, Selection::All));
    let mut events = Vec::new();
    while events.len() < 6 {
        // Only a hang ends this early: the fake answers at once.
        let event = worker.events.recv_timeout(Duration::from_secs(30)).unwrap();
        events.push(event);
    }
    assert_eq!(events[0], Event::Games(Err(Error::NotSignedIn)));
    assert!(matches!(events[1], Event::Qr(QrEvent::Code(_))));
    assert_eq!(events[2], Event::Qr(QrEvent::Scanned));
    assert_eq!(events[3], Event::Login(Ok("scanned".into())));
    assert_eq!(events[4], Event::Games(Ok(vec![Game::new(1, "One")])));
    assert_eq!(events[5], Event::Unlock(1, Ok(Outcome::default())));
    assert_eq!(worker.poll(), None);
}
