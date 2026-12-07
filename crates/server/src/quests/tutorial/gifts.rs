//! Making the tutorial's `Gift`s into items (`shared::tutorial::Gift`): the
//! chest's things, the cook's handout and the rewards, each with an id of its
//! own, rolled for the character's body like any new item.

use shared::creature::CreatureKind;
use shared::farmyard::new_egg;
use shared::herb::Stat;
use shared::item::{Item, MadeAt};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::livestock::Livestock;
use shared::potion::{BottleForm, Contents, Dose, Liquid, Water};
use shared::recipe::{RecipeForm, new_item as new_scroll};
use shared::tutorial::Gift;
use shared::vessel::{VesselForm, VesselKind};

use crate::ids::new_id;

/// The kept animal whose eggs the cook hands over.
const HEN: &str = "chicken";
/// How strong Garrick's Mana potion is: a modest dose.
const MANA_STEP: i16 = 3;

/// `gift` as items for a character of `creature`: none if it can't be made
/// (a server without hens).
pub(crate) fn gift_items(gift: &Gift, creature: CreatureKind, made_at: MadeAt) -> Vec<Item> {
    let made_at = Some(made_at);
    match gift {
        Gift::Eggs(count) => (Livestock::built_in().get(HEN))
            .and_then(|hen| new_egg(hen, *count, new_id(), made_at))
            .into_iter()
            .collect(),
        Gift::Recipe(dish) => vec![new_scroll(
            RecipeForm::cooking(dish.clone()),
            1,
            new_id(),
            made_at,
        )],
        Gift::Waterskin => {
            let mut skin = plain(gift, creature, made_at);
            skin.form = Some(ItemForm::Vessel(VesselForm::new(VesselKind::Waterskin)));
            vec![skin]
        }
        Gift::Water(count) => {
            let mut bottle = plain(gift, creature, made_at);
            bottle.form = Some(ItemForm::Bottle(BottleForm::new(
                Some(Liquid::Water(Water::Plain)),
                bottle_look(&bottle),
            )));
            bottle.count = *count;
            vec![bottle]
        }
        Gift::ManaPotion => {
            let mut bottle = plain(gift, creature, made_at);
            let look = bottle_look(&bottle);
            let mana = Contents::new([Dose {
                stat: Stat::Mana,
                step: MANA_STEP,
            }]);
            bottle.form = Some(ItemForm::Bottle(BottleForm::new(
                Some(Liquid::Potion(mana)),
                look,
            )));
            vec![bottle]
        }
        // Candles are one item however many (a table's set of them).
        Gift::Item(_) | Gift::Candles(_) | Gift::KitchenKnife => {
            vec![plain(gift, creature, made_at)]
        }
    }
}

/// The look a bottle was rolled with, kept when it is filled.
fn bottle_look(bottle: &Item) -> u64 {
    match &bottle.form {
        Some(ItemForm::Bottle(form)) => form.look,
        _ => 0,
    }
}

/// An item of the gift's kind rolled as usual, at its quality.
fn plain(gift: &Gift, creature: CreatureKind, made_at: Option<MadeAt>) -> Item {
    let order = ItemOrder::plain(gift.kind(), gift.quality());
    let id = new_id();
    make_item(&order, creature, id, id.seed(), made_at, &mut new_id)
}
