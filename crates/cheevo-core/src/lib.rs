//! cheevo's domain, without any IO: [`Game`]s and finding one, their [`Achievement`]s, and
//! what choosing some of them comes to ([`plan()`]).

pub mod achievement;
pub mod game;
pub mod plan;
pub mod text;

pub use achievement::{Achievement, Unlock};
pub use game::{Game, search};
pub use plan::{Plan, PlanError, Selection, plan};
pub use text::printable;
