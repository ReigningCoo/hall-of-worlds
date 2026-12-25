//! A pet for sale: `ItemKind::Pet` with a `PetForm` saying which animal it
//! is, what its body is rolled from and the name it answers to until its
//! buyer names it. Never counted, no quality.

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Shape};
use crate::item_form::ItemForm;
use crate::livestock::LivestockDef;
use crate::rng::Seed;

/// What the kind of item weighs with no form to say which animal it is (one
/// with a form weighs what its creature does). A pet is never carried:
/// bought, it follows.
pub const PET_GRAMS: u32 = 1000;

/// Which pet, as a shop has it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PetForm {
    /// The animal's key (`LivestockDef::key`).
    pub animal: String,
    /// Its kind of creature (the animal's `kind`).
    pub creature: CreatureKind,
    /// What its body (and gender) is rolled from, kept when it is bought.
    pub seed: Seed,
    /// The name it is sold with, which its buyer is asked to change.
    pub name: String,
}

impl PetForm {
    /// `animal` as a pet, rolled from `seed`; `None` for one with no
    /// creature kind of its own.
    pub fn of(animal: &LivestockDef, seed: Seed) -> Option<Self> {
        Some(Self {
            animal: animal.key.clone(),
            creature: animal.kind?,
            seed,
            name: crate::story::animal_name(seed.derive("pet for sale")),
        })
    }

    /// What it is called in the stock: the animal's name ("Rabbit").
    pub fn name(&self) -> String {
        (crate::livestock::Livestock::built_in().get(&self.animal))
            .map_or_else(|| "Pet".to_owned(), |def| def.name.clone())
    }

    /// The cells one takes up in a shop's stock.
    pub fn shape(&self) -> Shape {
        Shape::rectangle(2, 2)
    }
}

/// `animal` for sale, as one new item with id `id`, its body rolled from the
/// id's seed. `None` for an animal with no creature kind.
pub fn new_pet(animal: &LivestockDef, id: Id, made_at: Option<MadeAt>) -> Option<Item> {
    let mut item = Item::new(id, ItemKind::Pet);
    item.made_at = made_at;
    item.form = Some(ItemForm::Pet(PetForm::of(animal, id.seed())?));
    Some(item)
}

impl Item {
    /// Which pet it is, if it is one for sale.
    pub fn pet(&self) -> Option<&PetForm> {
        match &self.form {
            Some(ItemForm::Pet(pet)) => Some(pet),
            _ => None,
        }
    }
}
