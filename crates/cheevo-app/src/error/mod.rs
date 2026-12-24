//! What can go wrong in a use case.

use cheevo_core::PlanError;

/// A use case that failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// No account is signed in, or Steam no longer accepts its token.
    #[error("not signed in to Steam; run `cheevo login`")]
    NotSignedIn,
    /// The selection can't be unlocked.
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// Steam, the network or the keyring failed; the text says what.
    #[error("{0}")]
    Steam(String),
}
