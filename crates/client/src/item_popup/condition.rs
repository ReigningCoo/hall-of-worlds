//! An item's condition line (durability plan PR 1): "Condition 87.4%", with
//! "(repairs to 95%)" when decay has lowered its ceiling, or "Broken", in
//! the colour of how well it works (`common::condition_colour`). Nothing for
//! an item as good as new. Kept apart from maturing clocks (a cask's ageing,
//! seasoning, resting), which say their own lines.

use bevy::prelude::*;
use shared::durability::{Condition, FULL};
use shared::item::Item;
use shared::lang::{Args, Lang};

use crate::common::{condition_colour, written};

/// The line for `item`'s top and its colour, or nothing if it is perfect.
pub(super) fn condition_line(item: &Item, lang: &Lang) -> Option<(String, Color)> {
    let condition = item.top().condition;
    if condition.is_perfect() {
        return None;
    }
    let colour = condition_colour(condition.effectiveness());
    Some((
        written(lang.render(key(condition), &args(condition))),
        colour,
    ))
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
