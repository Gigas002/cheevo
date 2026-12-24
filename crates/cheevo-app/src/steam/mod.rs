//! The port to Steam. `cheevo-steam` implements it; tests have a fake. Calls block, so an
//! interactive frontend makes them on a [`crate::worker`].

use cheevo_core::{Achievement, Game};

use crate::Error;

/// Steam, as the use cases need it.
pub trait Steam: Send {
    /// The stored account's name, without asking Steam.
    fn account(&self) -> Option<String>;

    /// Signs in with a password, asking on the terminal for a Steam Guard code if one is
    /// needed, and stores the session. Returns the account's name.
    ///
    /// # Errors
    ///
    /// [`Error::Steam`] when Steam refuses, or the session can't be stored.
    fn login(&mut self, password: Password) -> Result<String, Error>;

    /// Signs in by a QR code scanned in the Steam app, and stores the session. Returns the
    /// account's name.
    ///
    /// # Errors
    ///
    /// [`Error::Steam`] when it is declined or runs out of time, or the session can't be
    /// stored.
    fn login_qr(&mut self, on_event: &mut dyn FnMut(QrEvent)) -> Result<String, Error>;

    /// Forgets the stored session and revokes it at Steam. When only the revoking fails, the
    /// session is still forgotten and the reason is returned.
    ///
    /// # Errors
    ///
    /// [`Error::Steam`] when the session can't be forgotten.
    fn logout(&mut self) -> Result<Option<String>, Error>;

    /// The account's games that have achievements or stats.
    ///
    /// # Errors
    ///
    /// [`Error::NotSignedIn`], or [`Error::Steam`].
    fn games(&mut self) -> Result<Vec<Game>, Error>;

    /// A game's achievements, as the account has them now.
    ///
    /// # Errors
    ///
    /// [`Error::NotSignedIn`], or [`Error::Steam`].
    fn achievements(&mut self, app_id: u32) -> Result<Vec<Achievement>, Error>;

    /// Unlocks the achievements called `names`. The caller has checked that they can be:
    /// [`crate::unlock()`] is the use case.
    ///
    /// # Errors
    ///
    /// [`Error::NotSignedIn`], or [`Error::Steam`].
    fn unlock(&mut self, app_id: u32, names: &[String]) -> Result<(), Error>;
}

/// An account name and its password. `Debug` doesn't show the password.
#[derive(Clone)]
pub struct Password {
    /// The account name.
    pub account: String,
    /// The password.
    pub password: String,
}

impl std::fmt::Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Password")
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

/// What happens during a QR sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrEvent {
    /// Show this address as a QR code, in place of any before it.
    Code(String),
    /// The code was scanned; Steam waits for the approval in its app.
    Scanned,
}

/// A Steam for tests: an account, games and achievements to hand out, and a record of what
/// was unlocked.
#[derive(Debug, Clone, Default)]
pub struct FakeSteam {
    /// The signed-in account.
    pub account: Option<String>,
    /// The library.
    pub games: Vec<Game>,
    /// Every game's achievements.
    pub achievements: Vec<Achievement>,
    /// API names Steam quietly doesn't unlock.
    pub ignored: Vec<String>,
    /// Every name sent to be unlocked.
    pub sent: Vec<String>,
}

impl FakeSteam {
    fn signed_in(&self) -> Result<(), Error> {
        self.account.as_ref().map(|_| ()).ok_or(Error::NotSignedIn)
    }
}

impl Steam for FakeSteam {
    fn account(&self) -> Option<String> {
        self.account.clone()
    }

    fn login(&mut self, password: Password) -> Result<String, Error> {
        self.account = Some(password.account.clone());
        Ok(password.account)
    }

    fn login_qr(&mut self, on_event: &mut dyn FnMut(QrEvent)) -> Result<String, Error> {
        on_event(QrEvent::Code("https://s.team/q/1/2".into()));
        on_event(QrEvent::Scanned);
        self.account = Some("scanned".into());
        Ok("scanned".into())
    }

    fn logout(&mut self) -> Result<Option<String>, Error> {
        self.account = None;
        Ok(None)
    }

    fn games(&mut self) -> Result<Vec<Game>, Error> {
        self.signed_in()?;
        Ok(self.games.clone())
    }

    fn achievements(&mut self, _app_id: u32) -> Result<Vec<Achievement>, Error> {
        self.signed_in()?;
        Ok(self.achievements.clone())
    }

    fn unlock(&mut self, _app_id: u32, names: &[String]) -> Result<(), Error> {
        self.signed_in()?;
        self.sent.extend_from_slice(names);
        for achievement in &mut self.achievements {
            let name = &achievement.api_name;
            if names.contains(name) && !self.ignored.contains(name) {
                achievement.unlocked = Some(cheevo_core::Unlock { time: Some(1) });
            }
        }
        Ok(())
    }
}
