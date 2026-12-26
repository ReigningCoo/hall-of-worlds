//! An item's condition line (durability plan PR 1): "Condition 87.4%", with
//! "(repairs to 95%)" when decay has lowered its ceiling, or "Broken", in
//! the colour of how well it works (`common::condition_colour`). Nothing for
//! an item as good as new. What decays (PR 2) says how fresh it is and
//! about how long it has left carried instead ("Fresh 87.4%, spoils in
//! about 12 hours"), even when fresh, longer for herbs in a Herb Pouch
//! (`durability::kept_times`); a salted hide that it keeps. Kept
//! apart from maturing clocks (a cask's ageing, seasoning, resting), which
//! say their own lines, and nothing while one still runs.

use bevy::prelude::*;
use shared::durability::{Condition, FULL, is_hide, lifetime, maturing, rules};
use shared::item::Item;
use shared::lang::{Args, Lang};

use crate::common::{condition_colour, written};

const HOUR: u64 = 3600;

/// The line for `item`'s top, lasting `kept` times longer for where it is
/// carried, and its colour, or nothing if it is perfect and doesn't decay.
pub(super) fn condition_line(item: &Item, kept: u64, lang: &Lang) -> Option<(String, Color)> {
    let top = item.top();
    let condition = top.condition;
    let colour = condition_colour(condition.effectiveness());
    if let Some(words) = freshness(top, kept, lang) {
        return Some((words, colour));
    }
    if condition.is_perfect() {
        return None;
    }
    Some((
        written(lang.render(key(condition), &args(condition))),
        colour,
    ))
}

/// How fresh something that decays is, if it does and is not maturing.
fn freshness(item: &Item, kept: u64, lang: &Lang) -> Option<String> {
    rules(item).decay?;
    if maturing(item) {
        return None;
    }
    let percent = percent(item.condition.now);
    let Some(life) = lifetime(item) else {
        // Kept from decaying: a salted hide.
        let kept = item.decay.salted && is_hide(item);
        return kept.then(|| written(lang.render("item-salted-kept", &Args::new())));
    };
    let hours = u64::from(item.condition.now) * life.seconds * kept / u64::from(FULL) / HOUR;
    let key = match (hours, item.decay.salted) {
        (0, _) => "item-fresh-soon",
        (_, true) => "item-fresh-salted",
        (_, false) => "item-fresh",
    };
    let args = Args::new()
        .text("percent", percent)
        .count("hours", hours.min(i64::MAX as u64) as i64);
    Some(written(lang.render(key, &args)))
}

/// Which message says it.
fn key(condition: Condition) -> &'static str {
    match (condition.is_broken(), condition.ceiling < FULL) {
        (true, false) => "item-broken",
        (true, true) => "item-broken-ceiling",
        (false, false) => "item-condition",
        (false, true) => "item-condition-ceiling",
    }
}

/// Its percentages, to a tenth, rounded down.
fn args(condition: Condition) -> Args {
    Args::new()
        .text("percent", percent(condition.now))
        .text("ceiling", percent(condition.ceiling))
}

/// Hundredths of a percent as a percentage to a tenth: "87.4", "100".
pub(super) fn percent(hundredths: u16) -> String {
    let tenths = hundredths / 10;
    match tenths % 10 {
        0 => (tenths / 10).to_string(),
        tenth => format!("{}.{tenth}", tenths / 10),
    }
}

#[cfg(test)]
mod tests;
