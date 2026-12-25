//! The axe Fell Tree and Cut Kindling are done with: a one-handed axe held,
//! not just carried (owner).

use crate::blade::{BladeForm, Family, Hands};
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
        let blade = one_handed_axe(item)?;
        // A worn axe works a step worse, a broken one not at all
        // (`durability`'s `tool_quality`).
        let quality = item.tool_quality()?;
        Some(Self {
            quality,
            hatchet: blade.name() == HATCHET,
        })
    }
}

/// This item's blade, if it is a one-handed axe, broken or not.
fn one_handed_axe(item: &Item) -> Option<&BladeForm> {
    match &item.form {
        Some(ItemForm::Blade(blade)) => {
            (blade.family == Family::Axe && blade.hands == Hands::One).then_some(blade)
        }
        _ => None,
    }
}

/// Whether this is a thing held in a hand (of what is worn).
fn is_in_hand(item: &Item) -> bool {
    (item.kind.def().wear).is_some_and(|wear| wear.locations.contains(&Location::Held))
}

impl Inventory {
    /// The one-handed axe held, if any: of two, a hatchet first, then the
    /// better.
    pub fn held_axe(&self) -> Option<HeldAxe> {
        self.held_axe_item().and_then(HeldAxe::of)
    }

    /// The item `held_axe` is, to wear it (durability plan PR 4).
    pub fn held_axe_item(&self) -> Option<&Item> {
        (self.worn.iter().filter(|item| is_in_hand(item)))
            .filter_map(|item| HeldAxe::of(item).map(|axe| (axe, item)))
            .max_by_key(|(axe, _)| (axe.hatchet, axe.quality))
            .map(|(_, item)| item)
    }

    /// Whether every one-handed axe held is broken, with at least one held:
    /// nothing can be felled until one is repaired.
    pub fn holds_only_broken_axes(&self) -> bool {
        let axe = |item: &Item| is_in_hand(item) && one_handed_axe(item).is_some();
        self.held_axe_item().is_none() && self.worn.iter().any(axe)
    }
}
