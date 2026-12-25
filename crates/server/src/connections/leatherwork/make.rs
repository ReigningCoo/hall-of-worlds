//! One run of a leatherwork making landing (`leatherwork.rs`, leatherwork
//! plan PR 5): each piece's grams and waste taken (`craft::take_material`,
//! the rest of a piece kept), the thread's grams (a sinew whole), the
//! buckles and rivets, the hot water's and finish's bottles given back
//! empty, the chance and luck rolled (`leatherwork::rolled`) and the item
//! made (`leatherwork::make`).

use bevy::prelude::*;
use shared::brewing::brewed_into;
use shared::craft::{MaterialUse, Taken, take_material};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::leatherwork::{MakeChecked, make, part_uses, rolled};
use shared::protocol::Leathered;

use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Takes `used` from the carried piece `part`, keeping the rest.
fn take_from(hands: &mut impl Hands, part: &Item, used: MaterialUse) {
    let mut left = part.clone();
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => drop(hands.inventory_mut().take_one(part.id, &mut new_id)),
        Some(Taken::Cut(_)) => {
            hands.inventory_mut().replace_carried(left);
        }
        None => {}
    }
}

/// Takes a carried bottle and gives it back empty.
fn empty_bottle(hands: &mut impl Hands, world: &mut ServerWorld, id: Id) {
    if let Some(bottle) = hands.inventory_mut().take_one(id, &mut new_id) {
        hands.give(world, brewed_into(bottle, None));
    }
}

/// Takes `count` of the carried metal of `kind` among `metal`, stack by
/// stack.
fn take_metal(hands: &mut impl Hands, metal: &[Item], kind: ItemKind, mut count: u32) {
    for part in metal.iter().filter(|part| part.kind == kind) {
        let here = count.min(part.count());
        let carried = hands.inventory_mut();
        let lifted = carried.lift_count(part.id, here, &mut new_id);
        lifted.and_then(|lifted| carried.hand_over(lifted));
        count -= here;
    }
}

/// Lands a checked making with these chance and luck rolls: what it made,
/// or `None` if its pieces no longer give enough (nothing is taken then).
pub(super) fn land_make(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &MakeChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Leathered> {
    let uses = checked.with_making(|making| part_uses(making, checked.product, checked.rolls));
    let uses = (uses.inspect_err(|why| debug!("Not at leatherwork: {why:?}"))).ok()?;
    for (part, used) in checked.leather.iter().zip(&uses.leather) {
        take_from(hands, part, *used);
    }
    if let Some(thread) = &checked.thread {
        let used = MaterialUse {
            grams: uses.thread,
            waste_percent: 0,
        };
        match thread.stock() {
            Some(_) => take_from(hands, thread, used),
            None => drop(hands.inventory_mut().take_one(thread.id, &mut new_id)),
        }
    }
    take_metal(
        hands,
        &checked.metal,
        ItemKind::Buckle,
        checked.product.buckles,
    );
    take_metal(hands, &checked.metal, ItemKind::Rivets, uses.rivets);
    let bottles = checked
        .water
        .iter()
        .chain(checked.finish.as_ref().map(|(_, id)| id));
    for &bottle in bottles.collect::<Vec<_>>() {
        empty_bottle(hands, world, bottle);
    }
    let Some(quality) = rolled(&checked.planned, chance_roll, luck_roll) else {
        return Some(Leathered::Failed);
    };
    let made_at = Some(world.made_now());
    let wearer = hands.inventory().creature;
    let history = checked.planned.history.clone();
    let made = checked.with_making(|making| {
        let product = checked.product;
        let ids = &mut new_id;
        make(
            making,
            product,
            &uses,
            history,
            quality,
            wearer,
            checked.rolls,
            made_at,
            ids,
        )
    });
    let made = match made {
        Ok(made) => made,
        Err(why) => {
            warn!("Leatherwork made nothing from a checked order: {why:?}");
            return Some(Leathered::Failed);
        }
    };
    let told = Leathered::Made {
        kind: made.kind,
        count: made.count(),
        quality: made.quality.unwrap_or(Quality::Common),
    };
    hands.show_made(&made);
    hands.give(world, made);
    Some(told)
}
