//! Smithing's part items' rows of the table of kinds (`def.rs`, smithing
//! plan PR 5): one row a kind of part, its form (`part::PartForm`) saying
//! its design, metal, name, cells and weight. These are only for one without
//! a form. Rivets, arrowheads and bolt heads are counted.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Smithing's part items (`part::PART_KINDS`).
    pub const fn is_part(self) -> bool {
        matches!(
            self,
            Self::Buckle
                | Self::Rivets
                | Self::WeaponHead
                | Self::Arrowheads
                | Self::BoltHeads
                | Self::CaskHoops
                | Self::CrossbowProd
                | Self::Fittings
        )
    }

    pub(super) const fn part_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            Self::Buckle => plain("Buckle", 20, square),
            Self::Rivets => plain("Rivets", 4, square).counted(),
            Self::WeaponHead => plain("Weapon Head", 800, Shape::rectangle(1, 2)),
            Self::Arrowheads => plain("Arrowheads", 10, square).counted(),
            Self::BoltHeads => plain("Bolt Heads", 15, square).counted(),
            Self::CaskHoops => plain("Cask Hoops", 6_000, Shape::rectangle(3, 3)),
            Self::CrossbowProd => plain("Crossbow Prod", 1_500, Shape::rectangle(4, 1)),
            _ => plain("Fittings", 150, square),
        }
    }
}
