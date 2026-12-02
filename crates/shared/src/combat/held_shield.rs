//! `HeldShield`: a shield in a creature's hand, for defending (shields plan:
//! blocking by facing is PR 3). A shield is never a weapon (`Weapon::of`).

use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::shield::Family;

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
        })
    }
}
