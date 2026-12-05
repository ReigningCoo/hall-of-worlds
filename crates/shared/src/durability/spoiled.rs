//! What a decayed stack becomes at 0% (owner): one `ItemKind::Spoiled`
//! item, Rotten Food, Waste or a Spoiled Potion by its rule, weighing what
//! the whole stack did and taking up the same cells, so it stays where it
//! lay or was carried.

use serde::{Deserialize, Serialize};

use super::{Condition, Decay, Spoils, decay_rule};
use crate::item::{Item, ItemKind, Shape};
use crate::item_form::ItemForm;

/// A spoiled item's form: which, its weight and its cells (at an ordinary
/// size, as the item it was).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SpoiledForm {
    pub spoils: Spoils,
    pub grams: u32,
    pub width: u8,
    pub height: u8,
}

impl SpoiledForm {
    pub fn name(&self) -> &'static str {
        match self.spoils {
            Spoils::RottenFood => "Rotten Food",
            Spoils::Waste => "Waste",
            Spoils::SpoiledPotion => "Spoiled Potion",
        }
    }

    pub fn shape(&self) -> Shape {
        Shape::rectangle(self.width.max(1), self.height.max(1))
    }
}

/// Turns the stack `item` into its spoiled form, keeping its id, size and
/// where it was made. Something with no decay rule is left alone.
pub fn spoil(item: &mut Item) {
    let Some(rule) = decay_rule(item.top()) else {
        return;
    };
    let grams = item.total_weight();
    let shape = item.form.as_ref().and_then(ItemForm::shape);
    let shape = shape.unwrap_or(item.kind.def().shape);
    let form = SpoiledForm {
        spoils: rule.spoils,
        grams,
        width: shape.width,
        height: shape.height,
    };
    item.kind = ItemKind::Spoiled;
    item.form = Some(ItemForm::Spoiled(form));
    item.quality = None;
    item.count = 1;
    item.above.clear();
    item.name = None;
    item.coating = None;
    item.quenched = None;
    item.condition = Condition::PERFECT;
    item.decay = Decay::default();
}

impl Item {
    /// What it is if it has spoiled.
    pub fn spoiled(&self) -> Option<&SpoiledForm> {
        match &self.form {
            Some(ItemForm::Spoiled(form)) => Some(form),
            _ => None,
        }
    }
}
