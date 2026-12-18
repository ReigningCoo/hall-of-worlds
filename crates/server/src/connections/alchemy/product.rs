//! What an Alchemy run made, given to anyone's hands (`give_product`).

use shared::alchemy::{Product, new_mixture};
use shared::brewing::brewed_into;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::ItemForm;
use shared::potion::{Liquid, Water};
use shared::protocol::Alchemised;
use shared::spell_scroll::INK_SCROLLS;

use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// `bottle` filled with `liquid` at `quality` (pure alcohol has none).
fn filled_with(mut bottle: Item, liquid: Liquid, quality: Option<Quality>) -> Item {
    bottle.quality = quality;
    bottle.form = Some(ItemForm::Bottle(bottle.bottle_refilled(Some(liquid))));
    bottle
}

/// Gives what a run made, at its quality: a mixture, or the first bottles
/// holding the potion or pure alcohol (one per 100 ml the process ended
/// with), the rest empty, as they all are for nothing or when it fails.
pub(super) fn give_product(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    product: Product,
    quality: Option<Quality>,
    bottles: Vec<Item>,
) -> Alchemised {
    let quality = quality.unwrap_or_default();
    let filled = match &product {
        Product::Potion { bottles, .. }
        | Product::Alcohol { bottles }
        | Product::Water { bottles }
        | Product::Dye { bottles, .. }
        | Product::Ink { bottles } => *bottles as usize,
        _ => 0,
    };
    let mut count = 0;
    for (at, bottle) in bottles.into_iter().enumerate() {
        let item = match &product {
            Product::Potion { contents, .. } if at < filled => {
                let mut potion = brewed_into(bottle, Some(contents.clone()));
                potion.quality = Some(quality);
                potion
            }
            Product::Alcohol { .. } if at < filled => filled_with(bottle, Liquid::Alcohol, None),
            Product::Water { .. } if at < filled => {
                filled_with(bottle, Liquid::Water(Water::Plain), None)
            }
            Product::Dye { tint, .. } if at < filled => {
                filled_with(bottle, Liquid::Dye(*tint), Some(quality))
            }
            Product::Ink { .. } if at < filled => {
                filled_with(bottle, Liquid::Ink(INK_SCROLLS), Some(quality))
            }
            _ => brewed_into(bottle, None),
        };
        count += u32::from(at < filled);
        hands.give(world, item);
    }
    match product {
        Product::Mixture { form, contents } => {
            let item = new_mixture(form, contents, quality, 1, new_id());
            let kind = item.kind;
            hands.give(world, item);
            Alchemised::Made {
                kind,
                count: 1,
                quality,
            }
        }
        Product::Potion { .. } | Product::Dye { .. } | Product::Ink { .. } => Alchemised::Made {
            kind: ItemKind::Bottle,
            count,
            quality,
        },
        Product::Alcohol { .. } => Alchemised::Alcohol { count },
        Product::Water { .. } => Alchemised::Water { count },
        Product::Nothing => Alchemised::Nothing,
    }
}
