//! A game's achievement, as the account has it.

#[cfg(test)]
mod tests;

/// An achievement.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Achievement {
    /// The name the game's code uses; unlocking goes by it.
    pub api_name: String,
    /// The name shown.
    pub name: String,
    /// What it is for; may be empty for a hidden one.
    pub description: String,
    /// Whether Steam hides its description until it is unlocked.
    pub hidden: bool,
    /// Whether only the game's servers or its publisher may set it, so Steam refuses it
    /// from here.
    pub protected: bool,
    /// The share of players who have it, 0 to 100, when Steam says.
    pub global_percent: Option<f32>,
    /// When it was unlocked; `None` while it is locked.
    pub unlocked: Option<Unlock>,
}

/// That an achievement is unlocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unlock {
    /// When, in Unix seconds, if Steam knows.
    pub time: Option<u32>,
}

impl Achievement {
    /// Whether it can be unlocked from here: it is locked and not protected.
    pub fn can_unlock(&self) -> bool {
        self.unlocked.is_none() && !self.protected
    }
}

impl Unlock {
    /// The day it was unlocked (UTC), as `2026-12-24`, if Steam knows.
    pub fn date(self) -> Option<String> {
        // Days to a date in the Gregorian calendar, by Howard Hinnant's `civil_from_days`:
        // years start in March, so the leap day is the last.
        let days = self.time? / 86_400 + 719_468;
        let era = days / 146_097;
        let day_of_era = days % 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted + 2) / 5 + 1;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        };
        let year = year_of_era + era * 400 + u32::from(month <= 2);
        Some(format!("{year}-{month:02}-{day:02}"))
    }
}
