//! What an armour item is made of at each place it guards: one construction and
//! material for a piece, each of its own pieces' for a set (a plate harness's
//! mail aventail is mail).

use super::cover::{FULL_COVER, form_cover};
use crate::armour::Construction;
use crate::creature::Location;
use crate::item::{Item, ItemCategory, ItemKind};
use crate::item_form::ItemForm;
use crate::material::Material;

/// One place an armour item guards: how it is made there, of what, and how much
/// of the place it covers, per mille (`FULL_COVER` all of it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub location: Location,
    pub construction: Construction,
    pub material: Material,
    pub cover: u32,
}

/// Every place an armour item guards, in its kind's order; nothing for what is
/// not armour, and no place it leaves bare or covers none of.
pub fn pieces(item: &Item) -> Vec<Piece> {
    if item.kind.category() != ItemCategory::Armour {
        return Vec::new();
    }
    let mut list = Vec::new();
    for location in item.worn_locations() {
        let found = match item.form.as_ref() {
            Some(ItemForm::Set(set)) => set_part(set, location),
            Some(form) => made_of(form).map(|(construction, material)| {
                (construction, material, form_cover(form, location))
            }),
            None => {
                let (construction, material) = formless(item.kind);
                Some((construction, material, FULL_COVER))
            }
        };
        if let Some((construction, material, cover)) = found
            && cover > 0
        {
            list.push(Piece {
                location,
                construction,
                material,
                cover,
            });
        }
    }
    list
}

/// A set's piece for a place: the one covering most of it, by its own make.
fn set_part(
    set: &crate::armour::set::SetForm,
    location: Location,
) -> Option<(Construction, Material, u32)> {
    let forms = [
        Some(ItemForm::Torso(set.torso)),
        set.head.map(ItemForm::Head),
        set.neck.map(ItemForm::Neck),
        set.shoulders.map(ItemForm::Shoulders),
        set.arms.map(ItemForm::Arms),
        set.waist.map(ItemForm::Waist),
        set.hands.map(ItemForm::Hands),
        set.legs.map(ItemForm::Legs),
        set.feet.map(ItemForm::Feet),
    ];
    forms
        .iter()
        .flatten()
        .filter_map(|form| {
            let (construction, material) = made_of(form)?;
            Some((construction, material, form_cover(form, location)))
        })
        .max_by_key(|&(_, _, cover)| cover)
        .filter(|&(_, _, cover)| cover > 0)
}

/// How a piece's form is made and of what.
fn made_of(form: &ItemForm) -> Option<(Construction, Material)> {
    Some(match form {
        ItemForm::Hands(form) => (form.construction, form.material),
        ItemForm::Shoulders(form) => (form.construction, form.material),
        ItemForm::Torso(form) => (form.construction, form.material),
        ItemForm::Head(form) => (form.construction, form.material),
        ItemForm::Arms(form) => (form.construction, form.material),
        ItemForm::Legs(form) => (form.construction, form.material),
        ItemForm::Waist(form) => (form.construction, form.material),
        ItemForm::Feet(form) => (form.construction, form.material),
        ItemForm::Neck(form) => (form.construction, form.material),
        ItemForm::Set(form) => (form.construction(), form.material()),
        _ => return None,
    })
}

/// What armour with no form is taken to be (a gambeson, barding, old saves):
/// padding for padded kinds, mail for mail ones, steel plate otherwise.
fn formless(kind: ItemKind) -> (Construction, Material) {
    use ItemKind as K;
    match kind {
        K::Gambeson
        | K::ArmingCap
        | K::ArmingVest
        | K::PaddedGloves
        | K::PaddedChausses
        | K::Collar => (Construction::Padded, Material::Linen),
        K::Coif | K::Aventail | K::Chausses | K::Barding => (Construction::Mail, Material::Iron),
        _ => (Construction::Plate, Material::Steel),
    }
}
