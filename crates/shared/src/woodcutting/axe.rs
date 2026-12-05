//! The axe Fell Tree and Cut Kindling are done with: a one-handed axe held,
//! not just carried (owner).

use crate::blade::{Family, Hands};
use crate::creature::Location;
use crate::item::{Inventory, Item, Quality};
use crate::item_form::ItemForm;

/// What a held one-handed axe brings to felling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldAxe {
    pub quality: Quality,
    /// A hatchet: any other axe takes half as long again (owner).
    pub hatchet: bool,
}

/// What a hatchet is called, by its own row or its generic cell
/// (`blade::table`'s axes, `blade::cells`).
const HATCHET: &str = "Hatchet";

impl HeldAxe {
    /// The axe this item is, if it is a one-handed one.
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Blade(blade)) = &item.form else {
            return None;
        };
        // A worn axe works a step worse, a broken one not at all
        // (`durability`'s `tool_quality`).
        let quality = item.tool_quality()?;
        (blade.family == Family::Axe && blade.hands == Hands::One).then(|| Self {
            quality,
            hatchet: blade.name() == HATCHET,
        })
    }
}

impl Inventory {
    /// The one-handed axe held, if any: of two, a hatchet first, then the
    /// better.
    pub fn held_axe(&self) -> Option<HeldAxe> {
        self.held_axe_item().and_then(HeldAxe::of)
    }

    /// The item `held_axe` is, to wear it (durability plan PR 4).
    pub fn held_axe_item(&self) -> Option<&Item> {
        let held = |item: &&Item| {
            (item.kind.def().wear).is_some_and(|wear| wear.locations.contains(&Location::Held))
        };
        (self.worn.iter().filter(held))
            .filter_map(|item| HeldAxe::of(item).map(|axe| (axe, item)))
            .max_by_key(|(axe, _)| (axe.hatchet, axe.quality))
            .map(|(_, item)| item)
    }
}
