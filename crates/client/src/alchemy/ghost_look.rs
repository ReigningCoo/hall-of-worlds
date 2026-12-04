//! What an alchemy ghost (`ghosts`) is drawn as, by `craft_panel::ghost_shown`:
//! a stand-in for what is wanted (a herb or fungus, a bottle of the liquid,
//! the solid; a Powder by its icon), faint, its tip naming it (a fungus as
//! the character knows it); and the source's space while the form a formula
//! starts from is missing.

use bevy::prelude::*;
use shared::alchemy::{Form, Solid, Wanted, new_salt, new_solid};
use shared::brewing::Ingredient;
use shared::fungus::{Fungi, FungusKnowledge};
use shared::herb::Herbs;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::item_form::ItemForm;
use shared::lang::Lang;
use shared::potion::BottleForm;
use shared::vegetable::Vegetables;

use super::bench::Bench;
use crate::common::item_name;
use crate::craft_panel;
use crate::dom::SlotShown;

/// What names a stand-in: the server's herbs, what the character knows of
/// fungi, the words.
pub(super) type Naming<'a> = (&'a Herbs, &'a FungusKnowledge, &'a Lang);

/// The step's `n`th ghost's look and tip, if it has one.
pub(super) fn ghost_shown(
    (bench, carried): (&Bench, &Inventory),
    (step, n): (usize, usize),
    (aimed, icon): (Option<bool>, Handle<Image>),
    (herbs, fungi, lang): Naming,
) -> Option<(SlotShown, String)> {
    let station = bench.steps.get(step)?;
    let ghost = station.ghosts(carried).get(n).copied()?;
    let wanted = station.wanted.get(ghost.input)?;
    let item = stand_in(wanted, herbs);
    let words = match (&item, wanted) {
        (_, Wanted::Powder) => "a Powder".to_owned(),
        (Some(item), _) => item_name(item, fungi, lang),
        (None, _) => "what it was written with".to_owned(),
    };
    let without = (words.as_str(), "make it without");
    Some(craft_panel::ghost_shown(
        (item.as_ref(), 1),
        icon,
        aimed,
        without,
    ))
}

/// The source's tip while the form a formula starts from is missing.
pub(super) fn source_missing_tip(bench: &Bench) -> Option<String> {
    let form = bench.wanted_source.filter(|_| bench.source_missing())?;
    let form = match form {
        Form::Paste => "Paste",
        Form::Ointment => "Ointment",
        Form::Powder | Form::Tincture => "Powder",
    };
    Some(format!("Missing a {form} to start from: drop one here"))
}

/// The usual item for what is wanted, if there is one to draw.
fn stand_in(wanted: &Wanted, herbs: &Herbs) -> Option<Item> {
    let id = Id::stand_in(0);
    match wanted {
        Wanted::Herb(key) => match key.ingredient {
            Ingredient::Herb => Some(shared::herb::new_item(herbs.get(&key.key)?, 1, id, None)),
            Ingredient::Fungus => {
                let def = Fungi::built_in().get(&key.key)?;
                Some(shared::fungus::new_item(def, 1, id, None))
            }
        },
        Wanted::Solvent(liquid) | Wanted::Liquid(liquid) | Wanted::Alcohol(liquid) => {
            let mut bottle = Item::new(id, ItemKind::Bottle);
            let form = BottleForm::new(Some(liquid.clone()), 0);
            bottle.form = Some(ItemForm::Bottle(form));
            Some(bottle)
        }
        Wanted::Solid(Solid::Salt) => Some(new_salt(1, id)),
        Wanted::Solid(Solid::Sulphur) => Some(new_solid(ItemKind::Sulphur, 1, id)),
        Wanted::Solid(Solid::Mercury) => Some(new_solid(ItemKind::Mercury, 1, id)),
        Wanted::Solid(Solid::Alum) => Some(new_solid(ItemKind::Alum, 1, id)),
        Wanted::Solid(Solid::AlumStone) => Some(new_solid(ItemKind::AlumStone, 1, id)),
        Wanted::Solid(Solid::Vegetable(tag)) => {
            let def = Vegetables::built_in().by_tag(*tag)?;
            Some(shared::vegetable::new_item(def, 1, id, None))
        }
        Wanted::Powder => None,
    }
}
