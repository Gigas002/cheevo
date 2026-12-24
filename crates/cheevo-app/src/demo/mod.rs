//! A made-up Steam to try cheevo with: nothing is read from an account or sent anywhere, and
//! what is unlocked is locked again the next time.

use std::time::{SystemTime, UNIX_EPOCH};

use cheevo_core::{Achievement, Game, Unlock};

use crate::{Error, Password, QrEvent, Steam};

#[cfg(test)]
mod tests;

/// The made-up account.
const ACCOUNT: &str = "demo";

/// The achievement that is never unlocked, as when Steam doesn't take one.
const REFUSED: &str = "STUBBORN";

/// A signed-in account with a few made-up games, which between them have every state an
/// achievement can be in.
#[derive(Debug, Clone)]
pub struct Demo {
    library: Vec<(Game, Vec<Achievement>)>,
}

impl Default for Demo {
    fn default() -> Self {
        let lighthouse = vec![
            unlocked("FIRST_LIGHT", "First Light", "Light the lamp", 91.4),
            unlocked("KEEPER", "Keeper", "Keep it lit for a week", 48.0),
            locked("STORM", "Through the Storm", "Bring ten ships home", 21.7),
            Achievement {
                hidden: true,
                ..locked("CELLAR", "What the Cellar Hides", "", 3.2)
            },
            Achievement {
                protected: true,
                ..locked("SEASON", "Season One", "Finish in the online top 100", 0.4)
            },
            locked(
                REFUSED,
                "Stubborn",
                "The demo's Steam never takes this one",
                1.1,
            ),
        ];
        let levels = (1..=60_u8).map(|level| {
            let api_name = format!("LEVEL_{level:02}");
            let name = format!("Level {level}");
            let percent = 100.0 - f32::from(level) * 1.5;
            if level <= 12 {
                unlocked(&api_name, &name, "Reach this level", percent)
            } else {
                locked(&api_name, &name, "Reach this level", percent)
            }
        });
        let done = vec![
            unlocked("START", "A Start", "Begin", 88.8),
            unlocked("END", "An End", "Finish", 35.5),
        ];
        Self {
            library: vec![
                (Game::new(1, "Demo: Lighthouse"), lighthouse),
                (Game::new(2, "Demo: Sixty Levels"), levels.collect()),
                (Game::new(3, "Demo: Short and Finished"), done),
                (Game::new(4, "Demo: Stats Only"), Vec::new()),
            ],
        }
    }
}

fn locked(api_name: &str, name: &str, description: &str, percent: f32) -> Achievement {
    Achievement {
        api_name: api_name.into(),
        name: name.into(),
        description: description.into(),
        global_percent: Some(percent),
        ..Achievement::default()
    }
}

fn unlocked(api_name: &str, name: &str, description: &str, percent: f32) -> Achievement {
    Achievement {
        unlocked: Some(Unlock {
            time: Some(1_700_000_000),
        }),
        ..locked(api_name, name, description, percent)
    }
}

impl Demo {
    fn game(&mut self, app_id: u32) -> Result<&mut Vec<Achievement>, Error> {
        self.library
            .iter_mut()
            .find(|(game, _)| game.app_id == app_id)
            .map(|(_, achievements)| achievements)
            .ok_or_else(|| Error::Steam(format!("the demo has no game {app_id}")))
    }
}

impl Steam for Demo {
    fn account(&self) -> Option<String> {
        Some(ACCOUNT.into())
    }

    fn login(&mut self, _password: Password) -> Result<String, Error> {
        Ok(ACCOUNT.into())
    }

    fn login_qr(&mut self, _on_event: &mut dyn FnMut(QrEvent)) -> Result<String, Error> {
        Ok(ACCOUNT.into())
    }

    fn logout(&mut self) -> Result<Option<String>, Error> {
        Ok(None)
    }

    fn games(&mut self) -> Result<Vec<Game>, Error> {
        Ok(self.library.iter().map(|(game, _)| game.clone()).collect())
    }

    fn achievements(&mut self, app_id: u32) -> Result<Vec<Achievement>, Error> {
        self.game(app_id).cloned()
    }

    fn unlock(&mut self, app_id: u32, names: &[String]) -> Result<(), Error> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok();
        let time = now.and_then(|now| u32::try_from(now.as_secs()).ok());
        for achievement in self.game(app_id)? {
            if names.contains(&achievement.api_name) && achievement.api_name != REFUSED {
                achievement.unlocked = Some(Unlock { time });
            }
        }
        Ok(())
    }
}
