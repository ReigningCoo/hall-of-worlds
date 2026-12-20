//! Where a wild tree's trunk stands in its cell (grass and wind plan PR 1,
//! owner 2026-12-19): not at the middle, which made woods a perfect grid, but
//! moved by a hash of the cell up to `TRUNK_JITTER` units each way. Creatures
//! walk round the trunk (`clearance`), so both sides work it out here; nothing
//! is saved. Fruit trees, vines and wild fruit plants keep their cell's middle.

use crate::rng::Seed;
use crate::spot::Spot;

/// How far a wild trunk may stand from its cell's middle, each way, in units
/// (240 a cell). Chosen so two trunks side by side are never closer than a
/// Medium creature can squeeze between (`clearance`'s trunks are 30 units
/// round): 240 − 2 × 48 − 60 leaves 84 units, a Medium one needing 80.
pub const TRUNK_JITTER: i64 = 48;

/// The trunk of a wild tree at cell `(x, y)`: its cell's middle moved by a
/// hash of the cell, at most `TRUNK_JITTER` units east or west and north or
/// south.
pub fn trunk_spot(x: i64, y: i64) -> Spot {
    let hash = Seed::new(0x7472_756e_6b73).at(&[x, y]);
    let span = (2 * TRUNK_JITTER + 1) as u64;
    let east = (hash % span) as i64 - TRUNK_JITTER;
    let south = ((hash >> 32) % span) as i64 - TRUNK_JITTER;
    Spot::middle_of((x, y)).offset(east, south)
}
