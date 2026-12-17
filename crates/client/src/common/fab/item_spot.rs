//! Items as what the menu of choices is about (FAB menu on items PR 1): a
//! right click, a right press held or a finger held on an item wherever one is
//! drawn opens the menu on it alone.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::Item;

/// Where an item the menu is about is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabItemPlace {
    /// In the own grid or a carried bag's.
    Carried,
    /// Worn, held or at the belt (the clothes, the belt's bag slots).
    Worn,
    /// In the bin.
    Bin,
    /// Lying in reach (the ground section, `common::GROUND`'s stock).
    Ground,
    /// In someone else's grid: a trade's side, a shop's stock, a bench's
    /// tools, by whose it is (`StockCell::with`).
    Stock(Id),
    /// Anywhere else an item is drawn (`widgets::ItemName`): only looked at.
    Shown,
    /// Written into text (`${item:…}`).
    Writing,
}

impl FabItemPlace {
    /// Carried or worn: `FabCategory::OwnItem`.
    pub fn is_own(self) -> bool {
        matches!(self, Self::Carried | Self::Worn)
    }
}

/// On a drawn item's cells where the client's copy isn't kept beside it
/// (`inventory`'s own cells): which item it is and where. Elsewhere
/// `StockCell` and `widgets::ItemName` say it with the copy.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FabItemSpot {
    pub item: Id,
    pub place: FabItemPlace,
}

/// The item written into text under the pointer last frame, if any
/// (`widgets`' items in writing): text has no node of its own per item.
#[derive(Resource, Default, Debug)]
pub struct WritingItemPointed(pub Option<Item>);

/// Examine picked on an item (`fab_menu`): `item_popup` opens its popup at
/// this point (interface pixels, `UiPointer`'s), already locked open.
#[derive(Message, Clone, Debug)]
pub struct ExamineItem(pub Item, pub Vec2);
