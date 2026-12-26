//! How long writing takes.

use super::{Medium, Way};

/// A rune in dirt or ink takes 10 seconds at 50% of its skill, falling evenly
/// to 5 at 100% (owner), in milliseconds.
const AT_HALF_MS: u32 = 10_000;
const MS_PER_PERCENT: u32 = 100;

/// How long one rune takes to write, in milliseconds, for someone with
/// `percent` in it. Spaces take no time.
pub fn rune_ms(medium: Medium, way: Way, percent: u32) -> u32 {
    let above_half = percent.clamp(50, 100) - 50;
    (AT_HALF_MS - above_half * MS_PER_PERCENT) * times_percent(medium, way) / 100
}

/// How much longer than in dirt it takes, in percent (Claude's first guesses:
/// the owner's rules are that cutting is slower, a hammer helps in wood, and
/// an athame in stone).
fn times_percent(medium: Medium, way: Way) -> u32 {
    match (medium, way) {
        (Medium::CutStone | Medium::Metal(_), _) => 600,
        (_, Way::Finger | Way::PenAndInk) => 100,
        (_, Way::HammerAndChisel | Way::Athame) => 150,
        (_, Way::Chisel | Way::Point) => 200,
        (_, Way::Knife) => 300,
    }
}
