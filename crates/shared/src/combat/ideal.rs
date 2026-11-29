//! The ideal damage of a weapon, for its popup: the blow alone (no Defence, no
//! armour) at a given strength, from the unluckiest to the luckiest.

use super::{Weapon, blow};

/// A blow's harm in thousandths of Health: at the least luck (`roll_blow`'s
/// 500), on average (1000) and at the most (1500).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageRange {
    pub low: u64,
    pub average: u64,
    pub high: u64,
}

/// What `weapon` does in the hands of someone this strong (with their
/// bonuses), before Defence and armour: the blow stage only.
pub fn ideal_damage(weapon: &Weapon, strength: u16) -> DamageRange {
    DamageRange {
        low: blow(weapon, strength, 500),
        average: blow(weapon, strength, 1000),
        high: blow(weapon, strength, 1500),
    }
}
