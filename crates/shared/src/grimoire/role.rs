//! `Role`: what a grimoire spell is for, so a mob can choose one for the
//! moment (heal itself when low, harm at range, ...).

use serde::{Deserialize, Serialize};

/// What a spell is for. A spell may have several.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    /// Heals the caster.
    HealSelf,
    /// Heals a friend.
    HealFriend,
    /// Harms an enemy.
    Harm,
    /// Guards the caster or a friend (Warding, Stoneskin, Illusion).
    Ward,
    /// Strengthens the caster or a friend (Blessing, Haste).
    Bless,
    /// Takes harmful spells off a friend (a step of Void alone).
    Dispel,
    /// Weakens an enemy (Curse, Slow, Weakness, paralysis).
    Weaken,
    /// Gets the caster away (Teleport, Fear, Haste).
    Escape,
}

impl Role {
    /// Every role, in this order.
    pub const ALL: [Self; 8] = [
        Self::HealSelf,
        Self::HealFriend,
        Self::Harm,
        Self::Ward,
        Self::Bless,
        Self::Dispel,
        Self::Weaken,
        Self::Escape,
    ];
}
