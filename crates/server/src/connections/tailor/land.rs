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
use shared::stock::new_item;
use shared::tailoring::{MakeChecked, ProcessChecked, make, offcuts, rolled, uses};

use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::give::give;
use crate::ids::new_id;

/// Takes `used` from the carried piece `part`, keeping the rest; whether
/// it held enough.
fn take_from(client: &mut Client, part: &Item, used: MaterialUse) -> bool {
    let mut left = part.clone();
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => client.inventory.take_one(part.id, &mut new_id).is_some(),
        Some(Taken::Cut(_)) => {
            client.inventory.replace_carried(left);
            true
        }
        None => false,
    }
}

/// Takes so many bottles from each carried stack and gives them back empty.
fn empty_bottles(client: &mut Client, world: &mut ServerWorld, stacks: &[(Id, u32)]) {
    for &(id, count) in stacks {
        for _ in 0..count {
            if let Some(bottle) = client.inventory.take_one(id, &mut new_id) {
                give(client, world, brewed_into(bottle, None));
            }
        }
    }
}

/// Lands a checked process with these chance and luck rolls: what it made.
pub(super) fn land_process(
    client: &mut Client,
    world: &mut ServerWorld,
    checked: &ProcessChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Tailored {
    for input in &checked.inputs {
        drop(client.inventory.take_one(input.id, &mut new_id));
    }
    let water = checked.water.map(|id| (id, 1));
    let bottles: Vec<(Id, u32)> = (checked.dye_stacks.iter().copied()).chain(water).collect();
    empty_bottles(client, world, &bottles);
    let Some(quality) = rolled(&checked.planned, chance_roll, luck_roll) else {
        return Tailored::Failed;
    };
    let made_at = Some(world.made_now());
    let processed = &checked.processed;
    let made = new_item(processed.form.clone(), quality, new_id(), made_at);
    let told = Tailored::Made {
        kind: made.kind,
        count: 1,
        grams: Some(processed.form.grams),
        quality,
    };
    give(client, world, made);
    if let Some(tow) = &processed.tow {
        give(
            client,
            world,
            new_item(tow.clone(), quality, new_id(), made_at),
        );
    }
    told
}

/// Lands a checked making with these chance and luck rolls: what it made,
/// or `None` if its pieces no longer give enough (nothing is taken then).
pub(super) fn land_make(
    client: &mut Client,
    world: &mut ServerWorld,
    checked: &MakeChecked,
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Tailored> {
    let work_piece = new_id();
    let skills = &client.sheet.skills;
    let used = checked.with_making(|making| uses(making, &checked.product, work_piece, skills));
    let used = (used.inspect_err(|why| debug!("Not at tailoring: {why:?}"))).ok()?;
    for (part, share) in checked.cloth.iter().zip(&used.cloth) {
        take_from(client, part, *share);
    }
    if let Some(thread) = &checked.thread {
        let share = MaterialUse {
            grams: used.thread,
            waste_percent: 0,
        };
        take_from(client, thread, share);
    }
    // A design's fur lining and gold thread (tailoring plan PR 3b).
    let trims = [(&checked.fur, used.fur), (&checked.gold, used.gold)];
    for (piece, grams) in trims {
        if let Some(piece) = piece {
            let share = MaterialUse {
                grams,
                waste_percent: 0,
            };
            take_from(client, piece, share);
        }
    }
    let potion = checked.potion.as_ref().map(|&(_, id)| (id, 1));
    let bottles: Vec<(Id, u32)> = (checked.dye_stacks.iter().copied()).chain(potion).collect();
    empty_bottles(client, world, &bottles);
    let Some(quality) = rolled(&checked.planned, chance_roll, luck_roll) else {
        return Some(Tailored::Failed);
    };
    let made_at = Some(world.made_now());
    let wearer = client.inventory.creature;
    let history = checked.planned.history.clone();
    let made = checked.with_making(|making| {
        let ids = &mut new_id;
        let product = &checked.product;
        let made = make(
            making, product, &used, history, quality, wearer, work_piece, made_at, ids,
        );
        made.map(|made| (made, offcuts(making, &used, new_id())))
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
    give(client, world, made);
    if let Some(offcut) = offcut {
        give(client, world, offcut);
    }
    Some(told)
}
