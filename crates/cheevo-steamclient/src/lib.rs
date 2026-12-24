//! Unlocks achievements the way a game does: through `steamclient.so` of the Steam client that
//! is running. cheevo's only crate with `unsafe` code.
//!
//! Steam ties a process to one app, by the `SteamAppId` it was started with, and a crash in
//! Valve's library takes the process with it. So [`unlock`] runs a child process per game:
//! the calling program again, with a hidden first argument. Every binary that calls it hands
//! over to [`run_if_worker`] before anything else.
//!
//! The interfaces and their order are those SamRewritten (GPL-3.0-only) uses.

mod error;
mod library;
mod sdk;
mod worker;

pub use error::Error;
pub use library::find_library;
pub use worker::{run_if_worker, unlock};
