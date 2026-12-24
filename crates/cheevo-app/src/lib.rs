//! cheevo's use cases, shared by every frontend: finding a game, reading its achievements and
//! unlocking them ([`unlock()`]), over the [`Steam`] port, and a [`worker`] that runs them off a
//! frontend's thread.

pub mod clock;
pub mod demo;
pub mod error;
pub mod qr;
pub mod steam;
pub mod unlock;
pub mod worker;

pub use clock::{Clock, ManualClock, SystemClock};
pub use demo::Demo;
pub use error::Error;
pub use steam::{Password, QrEvent, Steam};
pub use unlock::{Outcome, library, unlock};
