//! Blunt weapons' rows of the table of kinds (`def.rs`, blunt weapons plan
//! PR 1): held in the hand, a two-handed one in both. Their forms say their
//! names, cells and weights (`shared::blunt`): these are only for one without.

use super::item_def::{HELD, plain};
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn blunt_def(self) -> ItemDef {
        let def = match self {
            Self::Club => plain("Club", 800, Shape::rectangle(1, 4)),
            Self::Mace => plain("Mace", 1000, Shape::rectangle(1, 3)),
            Self::Hammer => plain("Hammer", 1000, Shape::rectangle(1, 3)),
            Self::Flail => plain("Flail", 1200, Shape::rectangle(1, 3)),
            Self::ChainWeapon => plain("Chain Weapon", 600, Shape::rectangle(1, 2)),
            Self::Staff => plain("Staff", 1000, Shape::rectangle(1, 8)),
            Self::FightingStick => plain("Fighting Stick", 400, Shape::rectangle(1, 3)),
            Self::Whip => plain("Whip", 300, Shape::rectangle(1, 2)),
            _ => plain("Knuckles", 250, Shape::rectangle(1, 1)),
        };
        def.worn(HELD)
    }
}
