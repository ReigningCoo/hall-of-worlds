//! The item a menu opens on (FAB menu on items PR 1): the nearest drawn item
//! to what is in front at the point, by `common::FabItemSpot` (the
//! inventory's own cells), `common::StockCell` (the ground section, shops,
//! trades, benches), `widgets::ItemName` (anywhere else), or an item in
//! writing (`common::WritingItemPointed`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::id::Id;
use shared::item::Item;

use crate::character::CharacterSheet;
use crate::common::{
    FabCategory, FabItemPlace, FabItemSpot, FabTarget, FabThing, GROUND, StockCell, Wording,
    WritingItemPointed, item_name,
};
use crate::widgets::ItemName;

/// An item found at a point: which, where it is drawn and the copy, if
/// kept beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemThere {
    pub id: Id,
    pub place: FabItemPlace,
    pub copy: Option<Item>,
}

/// What marks drawn items.
#[derive(SystemParam)]
pub struct DrawnItems<'w, 's> {
    spots: Query<'w, 's, &'static FabItemSpot>,
    stock: Query<'w, 's, &'static StockCell>,
    names: Query<'w, 's, &'static ItemName>,
    writing: Res<'w, WritingItemPointed>,
}

impl DrawnItems<'_, '_> {
    /// The item nearest the front of `chain` (`dom::Hit`'s, or
    /// `dom::Finder`'s for a finger), if any.
    pub fn at(&self, chain: &[Entity]) -> Option<ItemThere> {
        let on_chain = chain.iter().find_map(|&entity| self.on(entity));
        // Writing has a node for all its words, not one per item.
        let writing = || {
            let item = self.writing.0.clone().filter(|_| !chain.is_empty())?;
            Some(ItemThere {
                id: item.id,
                place: FabItemPlace::Writing,
                copy: Some(item),
            })
        };
        on_chain.or_else(writing)
    }

    /// The item drawn by this node, if any.
    fn on(&self, entity: Entity) -> Option<ItemThere> {
        if let Ok(spot) = self.spots.get(entity) {
            return Some(ItemThere {
                id: spot.item,
                place: spot.place,
                copy: None,
            });
        }
        if let Ok(cell) = self.stock.get(entity) {
            let place = match cell.with == GROUND {
                true => FabItemPlace::Ground,
                false => FabItemPlace::Stock(cell.with),
            };
            return Some(ItemThere {
                id: cell.item.id,
                place,
                copy: Some(cell.item.clone()),
            });
        }
        let ItemName(item) = self.names.get(entity).ok()?;
        Some(ItemThere {
            id: item.id,
            place: FabItemPlace::Shown,
            copy: Some(item.clone()),
        })
    }

    /// Whether the item is still drawn where the menu found it (an item in
    /// writing is taken to stay).
    pub fn still_drawn(&self, id: Id, place: FabItemPlace) -> bool {
        match place {
            FabItemPlace::Writing => true,
            FabItemPlace::Shown => self.names.iter().any(|ItemName(item)| item.id == id),
            FabItemPlace::Ground | FabItemPlace::Stock(_) => {
                self.stock.iter().any(|cell| cell.item.id == id)
            }
            _ => self.spots.iter().any(|spot| spot.item == id),
        }
    }
}

/// The menu's one thing for an item at `at` (window pixels): named once its
/// copy is known (`name_items`).
pub fn item_target(there: ItemThere, at: Vec2) -> FabTarget {
    let mut target = FabTarget::new(FabThing::Item(there.id), "Item", at);
    let categories = &mut target.categories;
    categories.add(FabCategory::Named);
    categories.add(FabCategory::Item);
    if there.place.is_own() {
        categories.add(FabCategory::OwnItem);
    }
    if there.place == FabItemPlace::Ground {
        categories.add(FabCategory::GroundItem);
    }
    target.item = Some((there.place, there.copy.map(Box::new)));
    target
}

/// Names an item the menu is about by its copy, as the hover box would (a
/// fungus as the character knows it); with no copy (gone from what is
/// carried), there is nothing to be about.
pub fn name_item(target: &mut FabTarget, sheet: &CharacterSheet, wording: &Wording) -> bool {
    let Some(item) = target.item() else {
        return false;
    };
    target.name = item_name(item.top(), &sheet.0.fungi, &wording.0);
    true
}

#[cfg(test)]
mod tests;
