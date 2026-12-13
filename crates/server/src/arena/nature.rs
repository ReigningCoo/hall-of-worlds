//! How true a bout's tested mobs were to their race's nature (its drives in
//! `shared::behaviour`): fighting with someone near about as often as its
//! aggression says, getting away when hurt as its courage says, and keeping
//! as close to its kin as its cohesion says.

use shared::behaviour::Behaviours;
use shared::creature::CreatureKind;

use super::tally::Tally;

/// How true to `kind`'s nature `tally` was, out of 1000.
pub(super) fn nature(kind: CreatureKind, tally: &Tally) -> u32 {
    let drives = Behaviours::built_in_ref().of(kind).drives;
    let mut parts = Vec::new();
    if let Some(engaged) = (tally.engaged * 1000).checked_div(tally.near) {
        parts.push(near_to(engaged, u32::from(drives.aggression) * 10));
    }
    if let Some(away) = (tally.retreating * 1000).checked_div(tally.hurt) {
        parts.push(near_to(
            away,
            1000 - u32::from(drives.courage.min(100)) * 10,
        ));
    }
    if tally.spread_seen > 0 {
        let spread = (tally.spread * 10 / u64::from(tally.spread_seen)) as u32;
        // Four cells off scores nothing.
        parts.push(near_to(spread * 25, spread_wanted(drives.cohesion) * 25));
    }
    match parts.len() {
        0 => 500,
        count => parts.iter().sum::<u32>() / count as u32,
    }
}

/// How far from its nearest kin (tenths of a cell) a race of `cohesion`
/// keeps: 1 cell at full cohesion, 9 at none.
pub(super) fn spread_wanted(cohesion: u8) -> u32 {
    10 + (100 - u32::from(cohesion.min(100))) * 8 / 10
}

/// Out of 1000, how near `got` is to `wanted` (both per mille): a whole
/// 1000 apart scores nothing, half as far apart half.
pub(super) fn near_to(got: u32, wanted: u32) -> u32 {
    1000u32.saturating_sub(got.abs_diff(wanted).min(1000))
}

#[cfg(test)]
mod tests;
