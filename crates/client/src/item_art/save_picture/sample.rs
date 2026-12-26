//! Any kind of item as the server might roll it, the same every time, for
//! `client.save_picture`: for looking at a kind without writing its form out.

use serde::Deserialize;
use shared::creature::Size;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{ItemForm, give_form};
use shared::potion::Liquid;

/// What to roll, among `client.save_picture`'s parameters.
#[derive(Deserialize)]
pub(super) struct Sample {
    kind: Option<ItemKind>,
    /// Common if not given.
    quality: Option<Quality>,
    /// Another seed, another item of the kind (1 if not given).
    seed: Option<u32>,
    /// What a bottle holds, instead of what was rolled.
    liquid: Option<Liquid>,
}

impl Sample {
    /// The item, if a kind is given.
    pub(super) fn item(self) -> Option<Item> {
        let seed = u128::from(self.seed.unwrap_or(1));
        let mut item = Item::new(Id::for_test(seed), self.kind?);
        item.quality = Some(self.quality.unwrap_or(Quality::Common));
        let mut gems = seed << 32;
        give_form(&mut item, Some(Size::Medium), &mut || {
            gems += 1;
            Id::for_test(gems)
        });
        if let Some(ItemForm::Bottle(bottle)) = &mut item.form
            && self.liquid.is_some()
        {
            *bottle = bottle.refilled(self.liquid);
        }
        Some(item)
    }
}
