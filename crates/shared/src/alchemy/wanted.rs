//! What a formula's step asks for, one input at a time (crafting panels
//! plan PR 6), and which carried items give each: a herb or fungus by key
//! (any quality), a liquid of its kind (a drink by what it was made from,
//! whatever its strength or age), a solid, any Powder; and a source by its
//! form. The Codex's Make fills these from what is carried, showing the
//! rest as ghosts.

use super::{Form, FormulaStep, HerbKey, Solid};
use crate::brewing::ingredient_of;
use crate::item::{Inventory, Item};
use crate::potion::Liquid;

/// One input a formula's step asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wanted {
    Herb(HerbKey),
    /// A Mortar's oil or pure alcohol.
    Solvent(Liquid),
    /// A Retort's 100 ml of liquid.
    Liquid(Liquid),
    Solid(Solid),
    /// An Alembic's drink or pure alcohol.
    Alcohol(Liquid),
    /// A Filter's Powder.
    Powder,
}

impl Wanted {
    /// Whether `item` (a stack's top) gives it.
    pub fn takes(&self, item: &Item) -> bool {
        match self {
            Self::Herb(key) => {
                ingredient_of(item).is_some_and(|(i, k)| i == key.ingredient && k == key.key)
            }
            Self::Solvent(liquid) | Self::Liquid(liquid) | Self::Alcohol(liquid) => {
                let held = item.bottle().and_then(|bottle| bottle.liquid.as_ref());
                held.is_some_and(|held| same_kind(held, liquid))
            }
            Self::Solid(solid) => Solid::of_item(item) == Some(*solid),
            Self::Powder => item.powder().is_some(),
        }
    }
}

impl FormulaStep {
    /// What it asks for, in the order its boxes take them: herbs then the
    /// solvent, liquids then the solid, the alcohol, the Powder.
    pub fn wanted(&self) -> Vec<Wanted> {
        let mut wanted = Vec::new();
        match self {
            Self::Mortar { herbs, solvent } => {
                wanted.extend(herbs.iter().cloned().map(Wanted::Herb));
                wanted.extend(solvent.clone().map(Wanted::Solvent));
            }
            Self::Retort { liquids, solid } => {
                wanted.extend(liquids.iter().cloned().map(Wanted::Liquid));
                wanted.extend(solid.map(Wanted::Solid));
            }
            Self::Alembic { alcohol } => wanted.extend(alcohol.clone().map(Wanted::Alcohol)),
            Self::Filter { powder } => wanted.extend(powder.as_ref().map(|_| Wanted::Powder)),
            Self::Crucible | Self::Pelican => {}
        }
        wanted
    }
}

/// Whether two liquids are of one kind for a formula: drinks by what they
/// were made from, the rest exactly.
pub fn same_kind(a: &Liquid, b: &Liquid) -> bool {
    match (a, b) {
        (Liquid::Drink(a), Liquid::Drink(b)) => a.base == b.base,
        _ => a == b,
    }
}

/// Whether `item` can be a formula's source of `form`.
pub fn source_takes(form: Form, item: &Item) -> bool {
    item.mixture().is_some_and(|(its, _)| its == form)
}

impl Inventory {
    /// Every carried stack (not worn) giving `wanted`, for a formula's Make.
    pub fn formula_stacks(&self, wanted: &Wanted) -> Vec<&Item> {
        let stacks = self.stacks_where(|top| wanted.takes(top));
        stacks
            .map(|(stack, _)| stack)
            .filter(|stack| !self.is_worn(stack.id))
            .collect()
    }

    /// Every carried stack (not worn) that can be a formula's source of
    /// `form`.
    pub fn source_stacks(&self, form: Form) -> Vec<&Item> {
        let stacks = self.stacks_where(|top| source_takes(form, top));
        stacks
            .map(|(stack, _)| stack)
            .filter(|stack| !self.is_worn(stack.id))
            .collect()
    }
}
