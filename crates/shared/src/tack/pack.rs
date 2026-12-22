//! A piece of tack's pack: the grid inside it by the size it was made for,
//! and where things given to a pet go (`Inventory::worn_pack`).

use super::Tack;
use crate::creature::Size;
use crate::id::Id;
use crate::item::{ContainerDef, Inventory, ItemKind};

/// Its grid (width, rows) and the most it holds in grams, by size: Claude's
/// first guesses. A collar's pouch takes a few small things; panniers'
/// two baskets more; saddlebags far more (owner: "far more storage").
pub const PACK_LIMITS: [(Tack, Size, (u8, u8), u32); 9] = [
    (Tack::Collar, Size::Small, (2, 1), 1_000),
    (Tack::Collar, Size::Medium, (2, 2), 2_000),
    (Tack::Collar, Size::Large, (3, 2), 3_000),
    (Tack::Belt, Size::Small, (3, 2), 2_000),
    (Tack::Belt, Size::Medium, (4, 3), 4_000),
    (Tack::Belt, Size::Large, (6, 3), 6_000),
    (Tack::Saddle, Size::Medium, (5, 4), 15_000),
    (Tack::Saddle, Size::Large, (8, 6), 40_000),
    (Tack::Saddle, Size::Huge, (8, 8), 60_000),
];

/// The grid inside `tack` made for `size`: the nearest row at or below it,
/// else the smallest (a size it never fits anyway).
pub fn pack_grid(tack: Tack, size: Size) -> ContainerDef {
    let rows = PACK_LIMITS.iter().filter(|row| row.0 == tack);
    let below = rows.clone().rfind(|row| row.1 <= size);
    let &(_, _, (width, height), most) = below
        .or_else(|| rows.clone().next())
        .expect("every piece has a row");
    ContainerDef {
        width,
        height,
        max_total: Some(most),
        // Nothing heavier than half of it in one, and never tied to a belt
        // (tack is worn instead).
        max_each: Some(most / 2),
        on_belt: false,
        ..ItemKind::Pouch.def().container.expect("a pouch has a grid")
    }
}

impl Inventory {
    /// A pet's: it carries only in the tack it wears (owner, 2026-12-17:
    /// "generally pets can't carry items"), so its own grid goes once
    /// nothing is left in it.
    pub fn as_pet(&mut self) {
        if self.items.is_empty() {
            self.size = (0, 0);
        }
    }

    /// The piece of tack worn, whose inside is a pet's pack: what is given
    /// to it goes there (`route_for`).
    pub fn worn_pack(&self) -> Option<Id> {
        let tack = self.worn.iter().find(|item| item.tack().is_some());
        tack.map(|item| item.id)
    }
}
