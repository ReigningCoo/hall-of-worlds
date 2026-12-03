//! `Fitted`: the weapon a weapon head or a crossbow prod becomes, shaped at
//! the anvil and kept whole on the part, so Woodwork's Joinery only adds the
//! wood (`with_wood`) and the weapon is the one the smith made.

use serde::{Deserialize, Serialize};

use crate::creature::Size;
use crate::item::ItemKind;
use crate::item_form::ItemForm;
use crate::material::Material;

/// The weapon a part becomes: its kind, size and form (a blade's, a blunt
/// weapon's or a crossbow's), its wood whatever was rolled until hafted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fitted {
    pub becomes: ItemKind,
    pub size: Size,
    pub weapon: ItemForm,
}

/// Grams at `size`: twice as big each way, eight times as heavy.
fn at(grams: u32, size: Size) -> u32 {
    let quarters = u64::from(size.quarters());
    (u64::from(grams) * quarters * quarters * quarters / 64) as u32
}

impl Fitted {
    /// The metal of its head or prod.
    pub fn metal(&self) -> Option<Material> {
        match &self.weapon {
            ItemForm::Blade(blade) => Some(blade.blade_metal),
            ItemForm::Blunt(blunt) => Some(blunt.head_material),
            ItemForm::Ranged(ranged) => Some(ranged.main),
            _ => None,
        }
    }

    /// What the head or prod alone weighs: the weapon less its haft or stock.
    pub fn grams(&self) -> u32 {
        let grams = match &self.weapon {
            ItemForm::Blade(blade) => blade.grams() - blade.handle_grams(),
            ItemForm::Blunt(blunt) => blunt.grams() - blunt.haft_grams(),
            ItemForm::Ranged(ranged) => ranged.prod_grams(),
            _ => 0,
        };
        at(grams, self.size).max(1)
    }

    /// The weapon's own name ("Bearded Axe").
    pub fn weapon_name(&self) -> String {
        self.weapon.name()
    }

    /// The weapon once hafted or stocked with `wood`: a blade's handle, a
    /// blunt weapon's haft, a crossbow's stock.
    pub fn with_wood(&self, wood: Material) -> ItemForm {
        let mut weapon = self.weapon.clone();
        match &mut weapon {
            ItemForm::Blade(blade) => blade.handle_material = wood,
            ItemForm::Blunt(blunt) => blunt.haft_material = wood,
            ItemForm::Ranged(ranged) => ranged.second = Some(wood),
            _ => {}
        }
        weapon
    }
}
