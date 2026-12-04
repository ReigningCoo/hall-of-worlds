//! `WareForm`: a ware made of something other than its usual material, and
//! what any item with a material of this sort is made of (`Item::made_of`).

use serde::{Deserialize, Serialize};

use crate::item::{Item, ItemKind};
use crate::item_form::{Field, ItemForm, Refused};
use crate::material::Material;

/// A ware (`ItemKind::usual_material`) of another material than its usual
/// one: "Earthenware Bowl", "Copper Alembic".
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WareForm {
    pub material: Material,
}

/// The form a new `kind` of ware gets when `asked` for a material: none for
/// its usual one or when nothing is asked; refused for a material it can't
/// be made of.
pub fn ware_to(kind: ItemKind, asked: Option<Material>) -> Result<Option<WareForm>, Refused> {
    match asked {
        None => Ok(None),
        Some(material) if Some(material) == kind.usual_material() => Ok(None),
        Some(material) if kind.ware_takes(material) => Ok(Some(WareForm { material })),
        Some(_) => Err(Refused(Field::Material)),
    }
}

impl Item {
    /// What it is made of, for wares, vessels and bottles: its form's, else
    /// its kind's usual material. None for anything else.
    pub fn made_of(&self) -> Option<Material> {
        match &self.form {
            Some(ItemForm::Ware(ware)) => Some(ware.material),
            Some(ItemForm::Vessel(vessel)) => Some(vessel.material()),
            Some(ItemForm::Bottle(bottle)) => Some(bottle.material()),
            _ => self.kind.usual_material(),
        }
    }
}
