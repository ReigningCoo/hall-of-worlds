//! Hirelings' behaviour scripts and toggles, in the manner of Baldur's Gate's
//! (companions plan PR 12 makes them work, on the mob brains).

use serde::{Deserialize, Serialize};

/// A hireling's behaviour script. Each starts on the one its skills and gear
/// suit (PR 12); the owner may choose another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Script {
    /// Keeps its distance and shoots (a bow and Ranged).
    Archer,
    /// Heals its friends first (healing spells).
    Healer,
    /// Stands by its owner behind a shield (a shield and Defence).
    Guardian,
    /// Hits hard and hardly flees (a heavy weapon, little fear).
    Berserker,
    /// Casts harmful spells from afar (offensive spells).
    Caster,
    /// Darts in and out with a light blade (a light blade and Sneak).
    Skirmisher,
}

impl Script {
    /// Every script, in the order the Companions panel lists them.
    pub const ALL: [Self; 6] = [
        Self::Archer,
        Self::Healer,
        Self::Guardian,
        Self::Berserker,
        Self::Caster,
        Self::Skirmisher,
    ];
}

/// A hireling's switches, set in the Companions panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Toggles {
    /// Drinks its potions when it would.
    pub potions: bool,
    /// Casts its spells.
    pub spells: bool,
    /// Picks up coins (shared with the owner by the agreed share).
    pub coins: bool,
    /// Holds its position in a fight rather than moving in.
    pub hold: bool,
}

impl Default for Toggles {
    fn default() -> Self {
        Self {
            potions: true,
            spells: true,
            coins: true,
            hold: false,
        }
    }
}
