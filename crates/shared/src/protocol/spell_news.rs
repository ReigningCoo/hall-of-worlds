//! Spells happening on a level (magic plan PR 7): for `ServerMessage::Spell`,
//! told to every player on the level so each client can draw them. Missiles
//! in flight have their own news (`MissileNews`). A trap's burst of fire,
//! spores or dust (traps plan PR 8) comes the same way, drawn as a spell's
//! clouds are.

use serde::{Deserialize, Serialize};

use crate::spell::{Look, Shown};
use crate::spot::Spot;

/// What a spell just did, to draw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellNews {
    /// A where step (not a missile) happened, as it looked.
    Where(Shown),
    /// An effect step landed on whoever stands at these spots.
    Landed { on: Vec<Spot>, look: Look },
    /// A spell left fog over these cells, `density` thick (`fog::FogDensity`;
    /// steam `fog::STEAM`, blocking sight), for `millis` real milliseconds
    /// (magic plan PR 11, fog plan PR 2).
    Clouds {
        cells: Vec<(i64, i64)>,
        millis: u32,
        density: crate::fog::FogDensity,
    },
    /// A Light lit these cells, its light reaching `reach` cells round each,
    /// for `millis` real milliseconds (magic plan PR 13); drawn only.
    Light {
        cells: Vec<(i64, i64)>,
        reach: u32,
        millis: u32,
    },
    /// Not a spell: a trap going off showed this over cells of the level
    /// (traps plan PR 8), drawn only.
    TrapBurst(crate::trap::TrapBurst),
}
