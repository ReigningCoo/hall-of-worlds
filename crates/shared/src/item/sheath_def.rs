//! Weapons' holders hung from the belt (`shared::sheath`, leatherwork plan PR 1):
//! their rows of the table of kinds (`def.rs`). Each holds one weapon of the
//! kinds it takes, fitting it by length (`sheath::takes`), whatever its cells:
//! these grids are only room enough for any of them. The form says its length,
//! name, cells and weight; these are only for one without.

use super::item_def::bag;
use super::{ItemDef, ItemKind, Shape};

/// Room for any weapon one of these takes: two cells wide for an axe's head,
/// and as long as a weapon can be.
const GRID: (u8, u8) = (2, super::MAX_SHAPE_SIDE);

impl ItemKind {
    /// Whether it is a weapon's holder hung from the belt (`shared::sheath`).
    pub const fn is_hanger(self) -> bool {
        matches!(self, Self::Sheath | Self::Scabbard | Self::Frog)
    }

    pub(super) const fn sheath_def(self) -> ItemDef {
        match self {
            Self::Sheath => bag("Sheath", 100, Shape::rectangle(1, 2), GRID, None, None)
                .hanging(&[ItemKind::Knife, ItemKind::Dagger]),
            Self::Scabbard => bag("Scabbard", 400, Shape::rectangle(1, 5), GRID, None, None)
                .hanging(&[ItemKind::ShortSword, ItemKind::Sword, ItemKind::Longsword]),
            _ => bag("Frog", 80, Shape::rectangle(1, 1), GRID, None, None).hanging(&[
                ItemKind::Axe,
                ItemKind::Mace,
                ItemKind::Hammer,
            ]),
        }
    }
}
