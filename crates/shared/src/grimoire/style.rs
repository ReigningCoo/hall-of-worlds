//! `MagicStyle`: how a caster likes to cast, as a weight for each role. A
//! mob's spells are picked by them, and later its choices are scored by them.

use serde::{Deserialize, Serialize};

use super::Role;
use crate::creature::CreatureKind;

/// A caster's style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MagicStyle {
    /// A little of everything.
    Generalist,
    /// Keeps itself and its band going.
    Healer,
    /// Harms from afar.
    Striker,
    /// Guards and strengthens its band.
    Warder,
    /// Weakens its enemies.
    Hexer,
}

impl MagicStyle {
    /// Every style, and how often a caster has it (first guesses).
    pub const ROLLED: [(Self, u64); 5] = [
        (Self::Generalist, 4),
        (Self::Healer, 2),
        (Self::Striker, 3),
        (Self::Warder, 2),
        (Self::Hexer, 2),
    ];

    /// The style every caster of a kind has, if its kind has one (bestiary
    /// plan PR 2: driders hex, centaurs ward their herd); other kinds' casters
    /// roll theirs from `ROLLED`.
    pub const fn of_kind(kind: CreatureKind) -> Option<Self> {
        match kind {
            CreatureKind::Drider => Some(Self::Hexer),
            CreatureKind::Centaur => Some(Self::Warder),
            _ => None,
        }
    }

    /// How much it likes spells of this role, 0 (never) to 10 (first guesses).
    pub const fn weight(self, role: Role) -> u32 {
        use Role::*;
        let row: [u32; 8] = match self {
            //                  HealSelf HealFriend Harm Ward Bless Dispel Weaken Escape
            Self::Generalist => [3, 2, 4, 2, 2, 1, 2, 2],
            Self::Healer => [4, 6, 1, 2, 3, 3, 1, 2],
            Self::Striker => [2, 1, 8, 1, 1, 0, 2, 2],
            Self::Warder => [3, 3, 1, 6, 4, 3, 1, 2],
            Self::Hexer => [2, 1, 3, 1, 1, 2, 7, 3],
        };
        let at = match role {
            HealSelf => 0,
            HealFriend => 1,
            Harm => 2,
            Ward => 3,
            Bless => 4,
            Dispel => 5,
            Weaken => 6,
            Escape => 7,
        };
        row[at]
    }

    /// How much it likes a spell with these roles: the best of them.
    pub fn likes(self, roles: &[Role]) -> u32 {
        roles
            .iter()
            .map(|&role| self.weight(role))
            .max()
            .unwrap_or(0)
    }
}
