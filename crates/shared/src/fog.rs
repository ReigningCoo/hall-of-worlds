//! Fog (fog plan PR 2): how thick fog is on a cell, and what it does to sight
//! and hearing. A level keeps its fog (`dungeon::Level::fog_at`): outdoor
//! weather fog on outside cells and spell fog (steam, later the Fog spell) by
//! cell, the larger counting. Sight lines add up the fog they cross and stop
//! at `OPAQUE`; light ignores it; noise is muffled by it as by walls.

/// How thick fog is on a cell: 0 (none) to 255 (steam, nothing seen through).
pub type FogDensity = u8;

/// Steam's density: the thickest, hiding what is behind a single cell.
pub const STEAM: FogDensity = 255;

/// The fog a line of sight may cross, added up over its cells (the two end
/// cells not counted), before it is stopped: one cell of steam, or about six
/// of thin mist (about 40).
pub const OPAQUE: u32 = 255;

/// What a line is for: sight is thinned by fog, light goes through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    /// Seeing: fog crossed adds up to `OPAQUE`.
    Sight,
    /// Lighting (by the rules): fog changes nothing.
    Light,
}

/// What a full `OPAQUE` of fog crossed leaves of a noise's reach, per mille:
/// about what a wall does (`noise::WALL_PER_MILLE`).
pub const FULL_FOG_PER_MILLE: u64 = 333;

/// `reach` (units) after crossing `fog` (densities added up): each full
/// `OPAQUE` leaves `FULL_FOG_PER_MILLE`, a part of one a share of that.
pub fn muffle(reach: u64, fog: u32) -> u64 {
    let whole = fog / OPAQUE;
    let part = u64::from(fog % OPAQUE);
    let mut left = reach;
    for _ in 0..whole {
        left = left * FULL_FOG_PER_MILLE / 1000;
        if left == 0 {
            return 0;
        }
    }
    let kept = 1000 - (1000 - FULL_FOG_PER_MILLE) * part / u64::from(OPAQUE);
    left * kept / 1000
}

#[cfg(test)]
mod tests;
