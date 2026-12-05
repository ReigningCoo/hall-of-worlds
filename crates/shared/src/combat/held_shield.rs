//! `HeldShield`: a shield in a creature's hand, for defending (shields plan:
//! blocking by facing is PR 3). A shield is never a weapon (`Weapon::of`).

use crate::creature::Size;
use crate::id::Id;
use crate::item::{Inventory, Item, Quality};
use crate::item_form::ItemForm;
use crate::shield::Family;

use super::Split;

/// A held shield: which item, its family (the Defence leaf it uses), and
/// what it weighs and how well it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldShield {
    pub id: Id,
    pub family: Family,
    pub grams: u32,
    pub quality: Quality,
    /// The size it was made at, for its cover (`ShieldForm::cover`).
    pub size: Size,
    /// Its face's area in cm², for its cover (`shield::cover_of`).
    pub face_cm2: u32,
    /// How its bash strikes (`ShieldForm::bash_split`, shields plan PR 7).
    pub bash: Split,
    /// Its main material's hardness (steel 100): what a blow on it, or its
    /// bash, wears by (durability plan PR 3).
    pub hardness: u16,
    /// How well it works at its condition, per mille: its Defence, its
    /// chance against shots and its bash times it, none broken.
    pub working: u16,
}

impl HeldShield {
    /// This item as a held shield, if it is one.
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Shield(shield)) = &item.form else {
            return None;
        };
        Some(Self {
            id: item.id,
            family: shield.family(),
            grams: item.total_weight(),
            quality: item.quality.unwrap_or_default(),
            size: item.made.size,
            face_cm2: shield.face_cm2(),
            bash: shield.bash_split(),
            hardness: crate::durability::hardness(shield.main),
            working: item.condition.effectiveness() / 10,
        })
    }
}

impl Inventory {
    /// The shield held in a hand, if any: not one slung on the back (Bash's,
    /// shields plan PR 7).
    pub fn held_shield(&self) -> Option<HeldShield> {
        (self.worn.iter())
            .filter(|item| item.is_held())
            .find_map(HeldShield::of)
    }
}
