//! One run of a woodworking making landing (`woodwork.rs`, woodwork plan
//! PR 3): each part's grams and waste taken (`craft::take_material`, the
//! rest of a piece kept where it was), the metal parts taken (a head a
//! piece of ammunition, else one: PR 10), the finish's bottle given back
//! empty, the chance and luck rolled (`woodwork::rolled`) and the item made
//! (`woodwork::make`) with its offcuts as kindling.

use bevy::prelude::*;
use shared::brewing::brewed_into;
use shared::craft::{MaterialUse, Taken, take_material};
use shared::item::{Item, Quality};
use shared::protocol::Woodworked;
use shared::woodwork::{Fit, MakeChecked, make, part_uses, rolled};

use crate::ServerWorld;
use crate::connections::hands::{Hands, keep_rest, take_piece};
use crate::ids::new_id;

/// Lands a checked making with these chance and luck rolls: what it made,
/// or `None` if its parts no longer give enough (nothing is taken then).
pub(super) fn land_make(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &MakeChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Woodworked> {
    let uses = checked.with_making(|making| part_uses(making, checked.product, checked.rolls));
    let uses = uses
        .inspect_err(|why| debug!("Not woodworking: {why:?}"))
        .ok()?;
    for (part, used) in checked.gathered.iter().zip(&uses) {
        for (piece, grams) in part.taking(used.taken()) {
            let used = MaterialUse {
                grams,
                waste_percent: 0,
            };
            let mut left = piece.clone();
            match take_material(&mut left, used, new_id()) {
                Some(Taken::Whole) => {
                    take_piece(hands, world, piece.id);
                }
                Some(Taken::Cut(_)) => keep_rest(hands, world, left),
                None => {}
            }
        }
    }
    for part in &checked.metal {
        let count = Fit::of(part).map_or(1, |fit| checked.product.uses_of(fit));
        let carried = hands.inventory_mut();
        let lifted = carried.lift_count(part.id, count, &mut new_id);
        lifted.and_then(|lifted| carried.hand_over(lifted));
    }
    if let Some((_, bottle)) = &checked.finish
        && let Some(bottle) = hands.inventory_mut().take_one(*bottle, &mut new_id)
    {
        hands.give(world, brewed_into(bottle, None));
    }
    let workbench = checked.place.workbench;
    let Some(quality) = rolled(&checked.planned, workbench, chance_roll, luck_roll) else {
        return Some(Woodworked::Failed);
    };
    let made_at = Some(world.made_now());
    let wearer = hands.inventory().creature;
    let history = checked.planned.history.clone();
    let made = checked.with_making(|making| {
        let product = checked.product;
        make(
            making,
            product,
            &uses,
            history,
            quality,
            wearer,
            checked.rolls,
            made_at,
            &mut new_id,
        )
    });
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            warn!("Woodwork made nothing from a checked order: {why:?}");
            return Some(Woodworked::Failed);
        }
    };
    let told = Woodworked::Made {
        kind: made.item.kind,
        count: made.item.count(),
        quality: made.item.quality.unwrap_or(Quality::Common),
        kindling: made.kindling.as_ref().map_or(0, Item::count),
    };
    hands.show_made(&made.item);
    hands.give(world, made.item);
    if let Some(kindling) = made.kindling {
        hands.give(world, kindling);
    }
    Some(told)
}
