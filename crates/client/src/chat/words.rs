//! A line as it is written: `[12:45pm] ` when the time is shown, a staff
//! mark, the name in bold coloured by where the speaker is, then the words;
//! `/me` lines as `* name words`, system lines after a gold `*** SYSTEM ***`,
//! group lines' words in the group's colour.

use bevy::prelude::*;
use shared::chat::Where;

use super::state::{Kind, Line};
use crate::common::{ChatPrefs, local_hour_minute};
use crate::widgets::Run;

/// The speaker on the hearer's planet.
pub(super) const SAME_PLANET: Color = Color::srgb(0.45, 0.85, 0.4);
/// The speaker in the Hall of Worlds or The Way Inn.
pub(super) const HALL_OR_INN: Color = Color::srgb(0.45, 0.7, 1.0);
/// The speaker on another planet.
pub(super) const ELSEWHERE: Color = Color::srgb(1.0, 0.62, 0.25);
/// The system mark and staff marks.
pub(super) const GOLD: Color = Color::srgb(1.0, 0.82, 0.3);
/// The time before a line.
const TIME: Color = Color::srgb(0.65, 0.65, 0.65);
/// What is said, and the player's own name.
const WORDS: Color = Color::WHITE;
/// What is said to the group.
pub(super) const GROUP_WORDS: Color = Color::srgb(0.67, 0.67, 1.0);

/// The mark before a system line.
pub(super) const SYSTEM_MARK: &str = "*** SYSTEM *** ";
/// The staff mark before a name, a crown from the icon font.
const STAFF_MARK: &str = "\u{1F451} ";

/// Which run of a line is its name, for clicks on it.
pub(super) const fn name_run(timed: bool, marked: bool) -> usize {
    timed as usize + marked as usize
}

/// The time as `[12:45pm] `, or `[12:45] ` on a 24-hour clock.
pub(super) fn time_words(hour: u8, minute: u8, clock_24: bool) -> String {
    if clock_24 {
        return format!("[{hour:02}:{minute:02}] ");
    }
    let half = if hour < 12 { "am" } else { "pm" };
    let hour = match hour % 12 {
        0 => 12,
        hour => hour,
    };
    format!("[{hour}:{minute:02}{half}] ")
}

/// The colour of a speaker's name: white for the player's own.
pub(super) fn name_colour(place: Where, own: bool) -> Color {
    match (own, place) {
        (true, _) => WORDS,
        (false, Where::Same) => SAME_PLANET,
        (false, Where::HallOrInn) => HALL_OR_INN,
        (false, Where::Elsewhere) => ELSEWHERE,
    }
}

/// The line's runs. `own` is the player's own name.
pub(super) fn runs(line: &Line, own: Option<&str>, prefs: ChatPrefs) -> Vec<Run> {
    let mut runs = Vec::new();
    if prefs.show_time {
        let (hour, minute) = local_hour_minute(line.at);
        runs.push(Run::plain(time_words(hour, minute, prefs.clock_24), TIME));
    }
    if line.kind == Kind::System {
        runs.push(Run {
            bold: true,
            ..Run::plain(SYSTEM_MARK, GOLD)
        });
        runs.push(Run::plain(line.text.clone(), WORDS));
        return runs;
    }
    if line.kind == Kind::Me {
        // Before the mark, so the name stays where `name_run` says.
        runs.push(Run::plain("* ", WORDS));
    }
    if line.mark.is_some() {
        runs.push(Run {
            icons: true,
            ..Run::plain(STAFF_MARK, GOLD)
        });
    }
    let is_own = own.is_some_and(|own| shared::name::key(own) == shared::name::key(&line.name));
    runs.push(Run {
        bold: true,
        ..Run::plain(line.name.clone(), name_colour(line.place, is_own))
    });
    let words = match line.kind {
        Kind::Me => format!(" {}", line.text),
        _ => format!(": {}", line.text),
    };
    let colour = match line.kind {
        Kind::Group => GROUP_WORDS,
        _ => WORDS,
    };
    runs.push(Run::plain(words, colour));
    runs
}

/// Which run is the name in a line of this kind, if it has one.
pub(super) fn name_at(line: &Line, prefs: ChatPrefs) -> Option<usize> {
    match line.kind {
        Kind::System => None,
        // `* ` comes first.
        Kind::Me => Some(name_run(prefs.show_time, line.mark.is_some()) + 1),
        Kind::Said | Kind::Group => Some(name_run(prefs.show_time, line.mark.is_some())),
    }
}
