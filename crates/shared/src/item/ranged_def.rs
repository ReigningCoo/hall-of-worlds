//! Ranged weapons' rows of the table of kinds (`def.rs`, ranged weapons plan
//! PR 1): held in the hand, a two-handed one in both (`wear::takes_one_place`).
//! Their forms say their names, cells and weights (`shared::ranged`): these
//! are only for one without.

use super::item_def::{HELD, plain};
use super::{ItemDef, ItemKind, Shape};

/// All but its top-right cell: an L.
const BOOMERANG: Shape = Shape::rectangle(2, 2).without(1 << 1);

impl ItemKind {
    pub(super) const fn ranged_def(self) -> ItemDef {
        let def = match self {
            Self::Bow => plain("Bow", 700, Shape::rectangle(1, 7)),
            Self::Crossbow => plain("Crossbow", 3000, Shape::rectangle(2, 4)),
            Self::Sling => plain("Sling", 50, Shape::rectangle(1, 1)),
            Self::ThrowingDart => plain("Throwing Dart", 150, Shape::rectangle(1, 2)),
            Self::ThrowingClub => plain("Throwing Stick", 500, Shape::rectangle(1, 3)),
            Self::Bolas => plain("Bolas", 450, Shape::rectangle(2, 1)),
            Self::ThrowingNet => plain("Throwing Net", 2500, Shape::rectangle(2, 2)),
            Self::Lasso => plain("Lasso", 1200, Shape::rectangle(2, 2)),
            Self::Blowgun => plain("Blowgun", 400, Shape::rectangle(1, 5)),
            Self::SpearThrower => plain("Spear-thrower", 250, Shape::rectangle(1, 3)),
            _ => plain("Boomerang", 100, BOOMERANG),
        };
        def.worn(HELD)
    }
}
