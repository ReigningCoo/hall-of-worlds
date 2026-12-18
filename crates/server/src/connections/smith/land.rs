//! One run of a smithing order landing (`smith.rs`, smithing plan PR 3):
//! the chance and luck rolled from a fresh seed (`craft::outcome`), what it
//! uses taken, and what it made given. Shaping cuts the blank's grams and
//! waste from the ingot (the rest kept as a smaller piece), weighed again
//! for the real work piece; welding and alloying use their ingots (and
//! steel's kindling) whole. Finishing takes the blank and the quench's
//! bottle (given back empty): on a failed chance or a failed quench the
//! blank comes back a step poorer, to be finished again (owner's). A key is
//! filed to the copied key's lock, which is kept. A whole weapon's handle
//! is fitted from the plank and leather given (PR 7), their grams taken;
//! armour's fitting is taken (plate's straps' leather and rivets, PR 8;
//! scales' backing and rivets, lamellae's laces, ring mail's leather, PR 9),
//! a scale coat given the backing it was fitted with; a pattern-welded
//! ingot's pattern goes on with its blank.

use bevy::prelude::*;
use shared::brewing::brewed_into;
use shared::craft::{CERTAIN, MaterialUse, Taken, finish_seed, outcome, take_material};
use shared::item::{Item, Quality};
use shared::protocol::Smithed;
use shared::rng::Seed;
use shared::smithing::{
    Fitting, HiltTaken, SmithChecked, SmithInputs, alloy_ingot, backed, blank_grams, completed,
    filed_to, fitting_use, hilt_use, hilted, ingot_of, ingot_use, patterned, product_grams,
    quench_failed, quench_fails, quench_holds, shaped, steps_of, weld_ingot,
};

use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Lands a checked run: what it made, or `None` if what it uses is no
/// longer there (nothing is taken then).
pub(super) fn land_checked(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &SmithChecked,
) -> Option<Smithed> {
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let mut roll = || rng.range_u64(0, u64::from(CERTAIN)) as u32;
    let (chance_roll, luck_roll, quench_roll) = (roll(), roll(), roll());
    let rolled = outcome(&checked.planned, chance_roll, luck_roll);
    let made_at = Some(world.made_now());
    let steps = steps_of(&checked.steps);
    let made = match &checked.inputs {
        SmithInputs::Shape {
            ingot,
            draft,
            blank,
            metal,
        } => {
            let id = new_id();
            let grams = product_grams(draft, *metal, finish_seed(id))?;
            let mut left = ingot.clone();
            match take_material(&mut left, ingot_use(*blank, grams, &steps), new_id())? {
                Taken::Whole => {
                    hands.inventory_mut().take_one(ingot.id, &mut new_id)?;
                }
                Taken::Cut(_) => {
                    hands.inventory_mut().replace_carried(left);
                }
            }
            let Some(quality) = rolled else {
                return Some(Smithed::Failed);
            };
            let materials = ingot.quality.unwrap_or(Quality::Common);
            let history = checked.planned.history.clone();
            let grams = blank_grams(*blank, grams);
            let ranks = (history, materials, quality);
            let mut piece = shaped(draft, *metal, grams, ranks, id, made_at);
            patterned(&mut piece, ingot);
            piece
        }
        SmithInputs::Finish {
            piece,
            draft,
            quench,
            lock,
            hilt,
        } => {
            let mut blank = hands.inventory_mut().take_one(piece.id, &mut new_id)?;
            if let Some((_, bottle)) = quench
                && let Some(bottle) = hands.inventory_mut().take_one(*bottle, &mut new_id)
            {
                hands.give(world, brewed_into(bottle, None));
            }
            let liquid = quench.as_ref().map(|(liquid, _)| liquid);
            let held = liquid.is_none_or(|liquid| {
                quench_holds(quench_fails(liquid, hands.skills()), quench_roll)
            });
            let Some(quality) = rolled.filter(|_| held) else {
                quench_failed(&mut blank);
                hands.give(world, blank);
                return Some(match held {
                    true => Smithed::Failed,
                    false => Smithed::QuenchFailed,
                });
            };
            let wearer = hands.inventory().creature;
            let ids = (new_id(), made_at);
            match completed(
                &blank,
                draft,
                &steps,
                liquid,
                quality,
                wearer,
                ids,
                &mut new_id,
            ) {
                Ok(mut item) => {
                    if let Some(lock) = lock {
                        filed_to(&mut item, *lock);
                    }
                    fit_hilt(hands, &mut item, hilt);
                    item
                }
                Err(why) => {
                    warn!("Smithing finished nothing from a checked order: {why:?}");
                    hands.give(world, blank);
                    return Some(Smithed::Failed);
                }
            }
        }
        SmithInputs::Weld { a, b, folds } => {
            let (one, two) = (ingot_of(a)?, ingot_of(b)?);
            take_whole(hands, &[a.id, b.id])?;
            let Some(quality) = rolled else {
                return Some(Smithed::Failed);
            };
            weld_ingot(one, two, (&steps, *folds), quality, new_id(), made_at)
        }
        SmithInputs::Alloy {
            a,
            b,
            kindling,
            metal,
        } => {
            let grams = [Some(a), b.as_ref()].into_iter().flatten();
            let grams: u32 = grams.filter_map(ingot_of).map(|(_, grams)| grams).sum();
            let ids: Vec<_> = [Some(a.id), b.as_ref().map(|b| b.id)]
                .into_iter()
                .flatten()
                .collect();
            take_whole(hands, &ids)?;
            if let Some((stack, pieces)) = *kindling {
                let part = hands.inventory_mut().lift_count(stack, pieces, &mut new_id);
                part.and_then(|part| hands.inventory_mut().hand_over(part))?;
            }
            let Some(quality) = rolled else {
                return Some(Smithed::Failed);
            };
            alloy_ingot(*metal, grams, quality, new_id(), made_at)
        }
    };
    Some(told(hands, world, made))
}

/// Gives a finished weapon the handle its Fit step was given (PR 7), and
/// takes what it uses of the plank and the leather: their grams for the
/// real item, at most what is left of them. Armour (PRs 8 and 9) takes its
/// fitting's Strap parts, leather or cloth and rivets instead, a scale coat given its
/// backing.
fn fit_hilt(hands: &mut impl Hands, item: &mut Item, hilt: &HiltTaken) {
    if let Some(fitting) = hilt.fitting {
        if let Some(backing) = hilt.backing {
            backed(item, backing);
        }
        let used = fitting_use(item, fitting);
        match hilt.leather {
            // Plate's Strap parts (leatherwork plan PR 5), counted.
            Some(straps) if fitting == Fitting::Straps => take_count(hands, straps, used.straps),
            Some(leather) => take_stock(hands, leather, used.leather),
            None => {}
        }
        if let Some(rivets) = hilt.rivets {
            take_count(hands, rivets, used.rivets);
        }
        return;
    }
    let Some(used) = hilt_use(item, hilt.of) else {
        return;
    };
    if !hilted(item, hilt.of) {
        return;
    }
    for (stack, grams) in [(hilt.wood, used.wood), (hilt.leather, used.leather)] {
        if let Some(stack) = stack {
            take_stock(hands, stack, grams);
        }
    }
}

/// Takes `count` of the carried counted stack `id`, at most what it holds.
fn take_count(hands: &mut impl Hands, id: shared::id::Id, count: u32) {
    let Some(have) = hands.inventory().carried_piece(id).map(Item::count) else {
        return;
    };
    let count = count.min(have);
    if count == 0 {
        return;
    }
    let part = hands.inventory_mut().lift_count(id, count, &mut new_id);
    if let Some(part) = part {
        hands.inventory_mut().hand_over(part);
    }
}

/// Takes `grams` of the carried stock `id`: the whole piece when that is
/// all of it, else a smaller piece left.
fn take_stock(hands: &mut impl Hands, id: shared::id::Id, grams: u32) {
    let Some(piece) = hands.inventory().carried_piece(id) else {
        return;
    };
    let mut left = piece.clone();
    let have = left.stock().map_or(0, |stock| stock.grams);
    let used = MaterialUse {
        grams: grams.min(have),
        waste_percent: 0,
    };
    if used.grams == 0 {
        return;
    }
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Cut(_)) => {
            hands.inventory_mut().replace_carried(left);
        }
        Some(Taken::Whole) => {
            hands.inventory_mut().take_one(id, &mut new_id);
        }
        None => {}
    }
}

/// Takes each carried item in `ids` whole; `None` (nothing taken) if one
/// isn't carried.
fn take_whole(hands: &mut impl Hands, ids: &[shared::id::Id]) -> Option<()> {
    let carried = |id: &shared::id::Id| hands.inventory().carried_piece(*id).is_some();
    if !ids.iter().all(carried) {
        return None;
    }
    for &id in ids {
        hands.inventory_mut().take_one(id, &mut new_id)?;
    }
    Some(())
}

/// Gives what a run made and says what it was.
fn told(hands: &mut impl Hands, world: &mut ServerWorld, made: Item) -> Smithed {
    let told = Smithed::Made {
        kind: made.kind,
        quality: made.quality.unwrap_or(Quality::Common),
    };
    hands.give(world, made);
    told
}
