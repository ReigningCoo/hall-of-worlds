//! How good a hireling is: rolled with them, raising (or for Poor, lowering)
//! every attribute of their body, and what that costs a day.

use crate::item::Quality;
use crate::rng::Rng;
use crate::sheet::{Attribute, Attributes};

/// How often each quality is on a board, Poor to Legendary (Claude's guess).
const ODDS: [(Quality, u64); 6] = [
    (Quality::Poor, 15),
    (Quality::Common, 50),
    (Quality::Uncommon, 22),
    (Quality::Rare, 9),
    (Quality::Epic, 3),
    (Quality::Legendary, 1),
];

/// A hireling's quality, rolled.
pub fn roll_quality(rng: &mut Rng) -> Quality {
    rng.pick_weighted(&ODDS)
}

/// Per cent added to every attribute by quality (Claude's guess).
pub fn quality_percent(quality: Quality) -> i32 {
    match quality {
        Quality::Poor => -10,
        Quality::Common => 0,
        Quality::Uncommon => 5,
        Quality::Rare => 10,
        Quality::Epic => 15,
        Quality::Legendary | Quality::Artifact => 20,
    }
}

/// Their attributes as rolled, raised by their quality (rounded down, at
/// least 1).
pub fn with_quality(mut attributes: Attributes, quality: Quality) -> Attributes {
    let percent = 100 + quality_percent(quality);
    for which in Attribute::ALL {
        let raised = i32::from(attributes.get(which)) * percent / 100;
        attributes.set(which, raised.clamp(1, i32::from(u16::MAX)) as u16);
    }
    attributes
}

/// Copper a world day by quality, each step double the last (Claude's
/// guess: a Common hireling 20 copper).
pub fn wage_of(quality: Quality) -> u32 {
    match quality {
        Quality::Poor => 10,
        Quality::Common => 20,
        Quality::Uncommon => 40,
        Quality::Rare => 80,
        Quality::Epic => 160,
        Quality::Legendary | Quality::Artifact => 320,
    }
}
