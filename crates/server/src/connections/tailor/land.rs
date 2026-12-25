//! One run of a tailoring order landing (`tailor.rs`, tailoring plan PR 5):
//! a process takes every piece going in, a making each piece of cloth's
//! share and offcuts (`craft::take_material`, the rest of a piece kept) and
//! the thread's grams; bottles of Dye, water and a potion are given back
//! empty; the chance and luck are rolled (`tailoring::rolled`) and, if it
//! succeeds, the piece made (with any tow combing left) or the item made
//! from the design (`tailoring::make`) and its offcuts given. A failure
//! uses everything up.

use bevy::prelude::*;
use shared::brewing::brewed_into;
use shared::craft::{MaterialUse, Taken, take_material};
use shared::id::Id;
use shared::item::{Item, Quality};
use shared::protocol::Tailored;
use shared::stock::new_pieces;
use shared::tailoring::{MakeChecked, ProcessChecked, make, offcuts, rolled};

use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// Takes `used` from the carried piece `part`, keeping the rest; whether
/// it held enough.
fn take_from(hands: &mut impl Hands, part: &Item, used: MaterialUse) -> bool {
    let mut left = part.clone();
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => hands
            .inventory_mut()
            .take_one(part.id, &mut new_id)
            .is_some(),
        Some(Taken::Cut(_)) => {
            hands.inventory_mut().replace_carried(left);
            true
        }
        None => false,
    }
}

/// Takes so many bottles from each carried stack and gives them back empty.
fn empty_bottles(hands: &mut impl Hands, world: &mut ServerWorld, stacks: &[(Id, u32)]) {
    for &(id, count) in stacks {
        for _ in 0..count {
            if let Some(bottle) = hands.inventory_mut().take_one(id, &mut new_id) {
                hands.give(world, brewed_into(bottle, None));
            }
        }
    }
}

/// Lands a checked process with these chance and luck rolls: what it made.
pub(super) fn land_process(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &ProcessChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Tailored {
    for input in &checked.inputs {
        drop(hands.inventory_mut().take_one(input.id, &mut new_id));
    }
    let water = checked.water.map(|id| (id, 1));
    let bottles: Vec<(Id, u32)> = (checked.dye_stacks.iter().copied()).chain(water).collect();
    empty_bottles(hands, world, &bottles);
    let Some(quality) = rolled(&checked.planned, chance_roll, luck_roll) else {
        return Tailored::Failed;
    };
    let made_at = Some(world.made_now());
    let processed = &checked.processed;
    // No piece heavier than its stock may be (`Stock::most_grams`).
    let made = new_pieces(&processed.form, quality, made_at, &mut new_id);
    let told = Tailored::Made {
        kind: processed.form.stock.kind(),
        count: made.len() as u32,
        grams: Some(processed.form.grams),
        quality,
    };
    let tow = (processed.tow.iter()).flat_map(|tow| new_pieces(tow, quality, made_at, &mut new_id));
    if let Some(first) = made.first() {
        hands.show_made(first);
    }
    for piece in made.into_iter().chain(tow) {
        hands.give(world, piece);
    }
    told
}

/// Lands a checked making with these chance and luck rolls: what it made,
/// or `None` if its pieces no longer give enough (nothing is taken then).
pub(super) fn land_make(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &MakeChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Tailored> {
    let used = &checked.uses;
    for (part, share) in checked.cloth.iter().zip(&used.cloth) {
        take_from(hands, part, *share);
    }
    if let Some(thread) = &checked.thread {
        let share = MaterialUse {
            grams: used.thread,
            waste_percent: 0,
        };
        take_from(hands, thread, share);
    }
    // A design's fur lining and gold thread (tailoring plan PR 3b).
    let trims = [(&checked.fur, used.fur), (&checked.gold, used.gold)];
    for (piece, grams) in trims {
        if let Some(piece) = piece {
            let share = MaterialUse {
                grams,
                waste_percent: 0,
            };
            take_from(hands, piece, share);
        }
    }
    let potion = checked.potion.as_ref().map(|&(_, id)| (id, 1));
    let bottles: Vec<(Id, u32)> = (checked.dye_stacks.iter().copied()).chain(potion).collect();
    empty_bottles(hands, world, &bottles);
    let Some(quality) = rolled(&checked.planned, chance_roll, luck_roll) else {
        return Some(Tailored::Failed);
    };
    let made_at = Some(world.made_now());
    let wearer = hands.inventory().creature;
    let history = checked.planned.history.clone();
    let made = checked.with_making(|making| {
        let ids = &mut new_id;
        let product = &checked.product;
        let made = make(
            making,
            product,
            used,
            history,
            quality,
            wearer,
            checked.rolls,
            made_at,
            ids,
        );
        made.map(|made| (made, offcuts(making, used, new_id())))
    });
    let (made, offcut) = match made {
        Ok(made) => made,
        Err(why) => {
            warn!("Tailoring made nothing from a checked order: {why:?}");
            return Some(Tailored::Failed);
        }
    };
    let told = Tailored::Made {
        kind: made.kind,
        count: made.count(),
        grams: None,
        quality: made.quality.unwrap_or(Quality::Common),
    };
    hands.show_made(&made);
    hands.give(world, made);
    if let Some(offcut) = offcut {
        hands.give(world, offcut);
    }
    Some(told)
}
