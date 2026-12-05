//! The effectiveness curve (owner): how well something used works at a
//! condition, weighted to the top end so it needn't be kept topped up.

use super::FULL;

/// How well an item works at `condition`, both in hundredths of a percent:
/// `1 − (1 − c)²`, so 75% works at 94%, 50% at 75%, 25% at 44% and 0% not at
/// all (broken). Whole numbers, so both sides agree. Colours follow it, not
/// the condition.
pub fn effectiveness(condition: u16) -> u16 {
    let lost = (FULL - condition.min(FULL)) as u32;
    let full = FULL as u32;
    (full - lost * lost / full) as u16
}
