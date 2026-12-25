//! What one Alchemy run uses, taken from anyone's hands (`use_up`).

use shared::alchemy::{AlchemyOrder, OrderStep};
use shared::brewing::brewed_into;
use shared::item::{Inventory, Item};
use shared::potion::Liquid;

use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Whether anything `order` uses is The Way Inn's own (`item::OfInn`), and so
/// what it makes.
pub(super) fn uses_inns(carried: &Inventory, order: &AlchemyOrder) -> bool {
    let steps = order.steps.iter().flat_map(|step| match step {
        OrderStep::Mortar { herbs, solvent } => herbs.iter().chain(solvent).copied().collect(),
        OrderStep::Retort { liquids, solid } => liquids.iter().chain(solid).copied().collect(),
        OrderStep::Alembic { alcohol: used } | OrderStep::Filter { powder: used } => {
            used.iter().copied().collect::<Vec<_>>()
        }
        OrderStep::Cupel | OrderStep::Pelican => Vec::new(),
    });
    (steps.chain(order.source)).any(|id| carried.find(id).is_some_and(Item::makes_inns))
}

/// Takes what one run uses: the source, one of each herb, the solvent (an
/// oil's bottle given back empty, pure alcohol's kept as a tincture's), the
/// liquids' bottles, returned for the product, the Retort's solid, the
/// Alembic's alcohol (its bottle given back empty) and the Filter's Powder.
pub(super) fn use_up(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    order: &AlchemyOrder,
) -> Vec<Item> {
    let mut bottles = Vec::new();
    if let Some(source) = order.source {
        hands.inventory_mut().take_one(source, &mut new_id);
    }
    for step in &order.steps {
        match step {
            OrderStep::Mortar { herbs, solvent } => {
                for &herb in herbs {
                    hands.inventory_mut().take_one(herb, &mut new_id);
                }
                let solvent =
                    solvent.and_then(|id| hands.inventory_mut().take_one(id, &mut new_id));
                match solvent {
                    Some(bottle) if holds(&bottle, &Liquid::Alcohol) => bottles.push(bottle),
                    Some(bottle) => hands.give(world, brewed_into(bottle, None)),
                    None => {}
                }
            }
            OrderStep::Retort { liquids, solid } => {
                for &liquid in liquids {
                    bottles.extend(hands.inventory_mut().take_one(liquid, &mut new_id));
                }
                if let Some(solid) = solid {
                    hands.inventory_mut().take_one(*solid, &mut new_id);
                }
            }
            OrderStep::Alembic { alcohol } => {
                let fed = alcohol.and_then(|id| hands.inventory_mut().take_one(id, &mut new_id));
                if let Some(bottle) = fed {
                    hands.give(world, brewed_into(bottle, None));
                }
            }
            OrderStep::Filter {
                powder: Some(powder),
            } => {
                hands.inventory_mut().take_one(*powder, &mut new_id);
            }
            OrderStep::Filter { powder: None } | OrderStep::Cupel | OrderStep::Pelican => {}
        }
    }
    bottles
}

/// Whether `bottle` holds `liquid`.
pub(super) fn holds(bottle: &Item, liquid: &Liquid) -> bool {
    bottle.bottle().and_then(|b| b.liquid.as_ref()) == Some(liquid)
}
