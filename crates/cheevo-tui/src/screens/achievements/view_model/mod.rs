//! The achievements as plain values; drawn by [`super::view`].

use std::time::Duration;

use cheevo_config::UnlockVia;
use cheevo_core::Achievement;
use cheevo_tui_ui::atoms::hint::Hint;
use cheevo_tui_ui::atoms::meter::Meter;
use cheevo_tui_ui::molecules::dialog::Dialog;
use cheevo_tui_ui::molecules::list::{Row, Tone};

use super::{Achievements, Busy, Notice};
use crate::widgets::chrome::{Props, Status};

/// What the achievements screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementsVm {
    /// The title, status and hints.
    pub chrome: Props,
    /// How many are unlocked.
    pub progress: Meter,
    /// The achievements.
    pub rows: Vec<Row>,
    /// The cursor's row.
    pub cursor: usize,
    /// The question before unlocking, while it is asked.
    pub review: Option<Dialog>,
}

/// The view of `screen` at `now`.
pub fn build(screen: &Achievements, now: Duration) -> AchievementsVm {
    let status = match (screen.busy, &screen.notice) {
        (Some(Busy::Loading), _) => Status::busy("Loading the achievements", now),
        (Some(Busy::Unlocking), _) => Status::busy("Unlocking", now),
        (None, Some(Notice::Info(text))) => Status::Info(text.clone()),
        (None, Some(Notice::Error(text))) => Status::Error(text.clone()),
        (None, None) if screen.all.is_empty() => Status::Info("This game has none".into()),
        (None, None) => Status::None,
    };
    let idle = screen.busy.is_none();
    let any = idle && screen.all.iter().any(Achievement::can_unlock);
    let shown = if screen.locked_only {
        "all"
    } else {
        "locked only"
    };
    let hints = vec![
        Hint::new("Space", "choose").enabled(any),
        Hint::new("a", "choose all").enabled(any),
        Hint::new("u", format!("unlock {}", screen.chosen.len()))
            .enabled(idle && !screen.chosen.is_empty()),
        Hint::new("l", format!("show {shown}")),
        Hint::new("r", "reload").enabled(idle),
        Hint::new("q", "back"),
    ];
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let unlocked = screen.all.iter().filter(|a| a.unlocked.is_some()).count();
    AchievementsVm {
        chrome: Props {
            title: screen.game.name.clone(),
            status,
            hints,
        },
        progress: Meter {
            label: "Unlocked".into(),
            value: count(unlocked),
            max: count(screen.all.len()),
        },
        rows: screen
            .visible()
            .into_iter()
            .map(|a| row(a, screen.chosen.contains(&a.api_name)))
            .collect(),
        cursor: screen.cursor,
        review: screen.reviewing.then(|| review(screen)),
    }
}

fn row(a: &Achievement, chosen: bool) -> Row {
    let (mark, tone) = if a.unlocked.is_some() {
        ("[x]", Tone::Done)
    } else if a.protected {
        ("[!]", Tone::Disabled)
    } else if chosen {
        ("[+]", Tone::Chosen)
    } else {
        ("[ ]", Tone::Plain)
    };
    let date = a.unlocked.and_then(|unlock| unlock.date());
    let percent = a.global_percent.map(|percent| format!("{percent:>5.1}%"));
    let right: Vec<String> = date.into_iter().chain(percent).collect();
    let note = if a.description.is_empty() && a.hidden {
        "(hidden)".to_owned()
    } else {
        a.description.clone()
    };
    Row {
        mark: mark.into(),
        text: a.name.clone(),
        note,
        right: right.join(" "),
        tone,
    }
}

fn review(screen: &Achievements) -> Dialog {
    let how = match screen.via {
        UnlockVia::Network => "Over cheevo's connection to Steam",
        UnlockVia::SteamClient => "Through the running Steam client",
    };
    // The name last and on its own: it can be too long for the dialog.
    let about = [
        format!("{how}. cheevo can't undo it."),
        format!("In {}:", screen.game.name),
    ];
    let names = screen.to_unlock().map(|a| format!("  {}", a.name));
    Dialog {
        title: format!("Unlock {}?", screen.chosen.len()),
        lines: about.into_iter().chain(names).collect(),
        hints: vec![Hint::new("y", "unlock"), Hint::new("n", "cancel")],
    }
}
