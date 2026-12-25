//! One run of a jewellery order landing (`jewellery.rs`, jewellery plan PR
//! 3), its chance and luck rolled (`jewellery::rolled`):
//! - a cut takes the abrasive's grams (carried, or from the Lapidary Wheel's
//!   storage, the rest kept) and the rough stone, giving the cut stone;
//! - a reset takes the piece and the gems to set, giving the piece reset and
//!   its old gems; a failure changes nothing;
//! - a making takes each cast row's ingot grams (the rest kept as a smaller
//!   piece), each blank worked whole, a cord only when finished, and a potion's bottle (given
//!   back empty), giving each row's blank, or the ring or necklace finished
//!   with the gems set (taken only then).
//!
//! A failed cut or making uses up what it took.

use bevy::prelude::*;
use shared::brewing::brewed_into;
use shared::craft::{MaterialUse, Taken, take_material};
use shared::crafting_bench::Craft;
use shared::item::{Item, Quality};
use shared::jewellery::{
    JewelChecked, JewelJob, Lane, cut_stone, made_blanks, made_item, reset, rolled,
};
use shared::protocol::Jewelled;

use super::shop::ShopHere;
use crate::ServerWorld;
use crate::connections::hands::Hands;
use crate::ids::new_id;
use crate::sites::{bench_tools, keep_bench};

/// Takes `used` from the carried piece `part`, keeping the rest; whether
/// it held enough.
fn take_from(hands: &mut impl Hands, part: &Item, used: MaterialUse) -> bool {
    let mut left = part.clone();
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => hands
            .inventory_mut()
            .take_named(part.id, &mut new_id)
            .is_some(),
        Some(Taken::Cut(_)) => {
            hands.inventory_mut().replace_carried(left);
            true
        }
        None => false,
    }
}

/// Takes `grams` of the abrasive, carried or from the Lapidary Wheel's
/// storage; whether there was enough.
fn take_abrasive(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&ShopHere, &JewelChecked),
    grams: u32,
) -> bool {
    let Some(abrasive) = &checked.abrasive else {
        return false;
    };
    let used = MaterialUse {
        grams,
        waste_percent: 0,
    };
    if !checked.abrasive_stored {
        return take_from(hands, abrasive, used);
    }
    let Some(key) = here.wheel else {
        return false;
    };
    let mut tools = bench_tools(world, key, Craft::LapidaryWheel);
    let Some(mut stored) = tools.take(abrasive.id) else {
        return false;
    };
    match take_material(&mut stored, used, new_id()) {
        Some(Taken::Whole) => {}
        Some(Taken::Cut(_)) => drop(tools.put(stored)),
        None => return false,
    }
    keep_bench(world, key, tools);
    true
}

/// Lands a checked run with these chance and luck rolls: what it made, or
/// `None` if what it uses no longer gives enough (nothing is taken then).
pub(super) fn land_checked(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (here, checked): (&ShopHere, &JewelChecked),
    (chance_roll, luck_roll): (u32, u32),
) -> Option<Jewelled> {
    let quality = rolled(&checked.planned, chance_roll, luck_roll);
    match &checked.job {
        JewelJob::Cut { grams, .. } => {
            if !take_abrasive(hands, world, (here, checked), *grams) {
                return None;
            }
            let rough = checked.top.as_ref()?;
            drop(hands.inventory_mut().take_named(rough.id, &mut new_id));
            let Some(quality) = quality else {
                return Some(Jewelled::Failed);
            };
            let job = &checked.job;
            let stone = checked.with_work(|work| cut_stone(work, job, quality, new_id()))?;
            Some(given(hands, world, vec![stone]))
        }
        JewelJob::Reset => {
            if quality.is_none() {
                return Some(Jewelled::Failed);
            }
            let piece = checked.top.as_ref()?;
            let gems: Vec<&Item> = checked.gems.iter().collect();
            let (piece_now, old) = reset(piece, &gems)?;
            drop(hands.inventory_mut().take_named(piece.id, &mut new_id));
            take_gems(hands, checked);
            let mut made = vec![piece_now];
            made.extend(old);
            Some(given(hands, world, made))
        }
        JewelJob::Make { .. } => land_make(hands, world, checked, quality),
    }
}

/// Takes the gems to set.
fn take_gems(hands: &mut impl Hands, checked: &JewelChecked) {
    for gem in &checked.gems {
        drop(hands.inventory_mut().take_named(gem.id, &mut new_id));
    }
}

/// Gives what was made: what to tell of it.
fn given(hands: &mut impl Hands, world: &mut ServerWorld, made: Vec<Item>) -> Jewelled {
    let Some(first) = made.first() else {
        return Jewelled::Failed;
    };
    let told = Jewelled::Made {
        kind: first.kind,
        count: made.len() as u32,
        quality: first.quality.unwrap_or(Quality::Common),
    };
    hands.show_made(first);
    for item in made {
        hands.give(world, item);
    }
    told
}

/// Lands a making: `quality` the rolled one, `None` if it failed.
fn land_make(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    checked: &JewelChecked,
    quality: Option<Quality>,
) -> Option<Jewelled> {
    let job = &checked.job;
    let JewelJob::Make {
        top,
        bottom,
        finishing,
        ..
    } = job
    else {
        return None;
    };
    let used = &checked.uses;
    let rows = [
        (top, &checked.top, used.top),
        (bottom, &checked.bottom, used.bottom),
    ];
    for (lane, piece, share) in rows {
        let Some(piece) = piece else { continue };
        match (lane, share) {
            (Lane::Cast(_), Some(share)) => {
                take_from(hands, piece, share);
            }
            // A mount or charm cast alone leaves the cord as it was.
            (Lane::Cord, _) if !*finishing => {}
            (Lane::Blank(_) | Lane::Cord, _) => {
                drop(hands.inventory_mut().take_named(piece.id, &mut new_id));
            }
            _ => {}
        }
    }
    if let Some((_, id)) = &checked.potion
        && let Some(bottle) = hands.inventory_mut().take_named(*id, &mut new_id)
    {
        hands.give(world, brewed_into(bottle, None));
    }
    let Some(quality) = quality else {
        return Some(Jewelled::Failed);
    };
    let made_at = Some(world.made_now());
    let history = &checked.planned.history;
    let made = checked.with_work(|work| match finishing {
        true => {
            let wearer = hands.inventory().creature;
            let done = (history, quality);
            let item = made_item(
                work,
                job,
                used,
                done,
                wearer,
                checked.rolls,
                made_at,
                &mut new_id,
            );
            item.inspect_err(|why| warn!("Jewellery made nothing from a checked order: {why:?}"))
                .map(|item| vec![item])
                .unwrap_or_default()
        }
        false => {
            let done = (&checked.histories, quality);
            made_blanks(work, job, used, done, checked.rolls, made_at, &mut new_id)
        }
    });
    if *finishing && !made.is_empty() {
        take_gems(hands, checked);
    }
    Some(given(hands, world, made))
}
