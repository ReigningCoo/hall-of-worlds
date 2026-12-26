//! What each input box takes, all carried (the server's rule): an ingot, a
//! blank to finish, kindling for steel, a bottle to quench in, a key to
//! copy, a plank and leather for a whole weapon's handle at Fit (PR 7), or
//! straps (Leatherwork's Strap parts) and rivets for plate at Fit (PR 8), leather or cloth
//! for scales' backing (with rivets), leather for lamellae's laces and ring
//! mail (PR 9).
//! On the whole row at most two ingots (a weld's or an alloy's two pieces),
//! one blank, one stack of kindling, one quench bottle, one key to copy (a
//! new key is filed to its lock), one plank, one piece of leather and one
//! stack of rivets; at
//! most `MOST_BOXES`
//! a step. Which goes with which steps is the rules' to say
//! (`Inventory::check_smithing`), shown beside the steps.

use shared::craft::Quench;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::smithing::{key_lock, workable};
use shared::stock::Stock;

use super::bench::{Kind, Station};
use crate::craft_panel::Refusal;

/// The most boxes a step shows.
pub(super) const MOST_BOXES: usize = 3;

/// Every kind of box.
const KINDS: [Kind; 8] = [
    Kind::Ingot,
    Kind::Blank,
    Kind::Kindling,
    Kind::Quench,
    Kind::Key,
    Kind::Wood,
    Kind::Leather,
    Kind::Rivets,
];

/// The most of each kind on the whole row.
fn most(kind: Kind) -> usize {
    match kind {
        Kind::Ingot => 2,
        Kind::Blank
        | Kind::Kindling
        | Kind::Quench
        | Kind::Key
        | Kind::Wood
        | Kind::Leather
        | Kind::Rivets => 1,
    }
}

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool) -> String {
    let takes = "An ingot (two to weld or alloy), dragon scales, a blank to finish, kindling to make \
        steel, a bottle of brine, water, oil or a potion to quench in, a key to copy, a \
        plank and leather for a weapon's handle at Fit, straps and rivets for plate, \
        leather or cloth for scales' backing and rivets, or leather for lamellae's \
        laces and ring mail at Fit; all carried";
    match filled {
        true => format!("{takes}. Click to take it out, or drag it to another box."),
        false => format!("{takes}."),
    }
}

/// The stack `id`, carried (not in the bin).
pub(super) fn to_hand(carried: &Inventory, id: Id) -> Option<&Item> {
    carried.carried_piece(id)
}

/// What `id` counts as in a box, or why it can't go in one.
pub(super) fn kind_of(carried: &Inventory, id: Id) -> Result<Kind, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let item = to_hand(carried, id).ok_or("Pick it up first")?;
    if workable(item).is_some() {
        return Ok(Kind::Ingot);
    }
    if item.work().is_some() {
        return Ok(Kind::Blank);
    }
    if item.kind == ItemKind::Kindling {
        return Ok(Kind::Kindling);
    }
    if key_lock(item).is_some() {
        return Ok(Kind::Key);
    }
    if item.kind == ItemKind::Rivets {
        return Ok(Kind::Rivets);
    }
    // Plate's Strap parts go in the leather box (leatherwork plan PR 5).
    if item.kind == ItemKind::Strap {
        return Ok(Kind::Leather);
    }
    match item.stock().map(|form| form.stock) {
        Some(Stock::Plank) => return Ok(Kind::Wood),
        // Cloth goes in the same box: scales' backing (PR 9).
        Some(Stock::Leather | Stock::Cloth) => return Ok(Kind::Leather),
        _ => {}
    }
    match Quench::of(item) {
        Some(_) => Ok(Kind::Quench),
        None => Err(
            "Only ingots, dragon scales, blanks, kindling, a bottle to quench in, a key to copy, a \
            plank, leather or cloth, straps and rivets",
        ),
    }
}

/// Whether a step keeps to its boxes, and a stack is never in two of them.
pub(super) fn station_ok(station: &Station) -> Result<(), Refusal> {
    if station.inputs.0.len() > MOST_BOXES {
        return Err("No room for more in this step");
    }
    Ok(())
}

/// Whether the whole row keeps to its limits, and a stack is in one box.
pub(super) fn bench_ok(steps: &[Station]) -> Result<(), Refusal> {
    let mut seen: Vec<Id> = Vec::new();
    let mut counts = [0usize; KINDS.len()];
    for station in steps {
        station_ok(station)?;
        for input in &station.inputs.0 {
            if seen.contains(&input.id) {
                return Err("Already in another box");
            }
            seen.push(input.id);
            counts[input.kind as usize] += 1;
        }
    }
    for kind in KINDS {
        if counts[kind as usize] > most(kind) {
            return Err(match kind {
                Kind::Ingot => "Two ingots at most: a weld's or an alloy's",
                Kind::Blank => "One blank at a time",
                Kind::Kindling => "One stack of kindling",
                Kind::Quench => "One bottle to quench in",
                Kind::Key => "One key to copy",
                Kind::Wood => "One plank for a handle",
                Kind::Leather => "One piece of leather or cloth, or stack of straps, for Fit",
                Kind::Rivets => "One stack of rivets",
            });
        }
    }
    Ok(())
}

/// Whether a step shows an empty box for more: room in it, and room on the
/// row for something.
pub(super) fn has_room(steps: &[Station], station: &Station) -> bool {
    let count = |kind: Kind| {
        (steps.iter())
            .map(|s| s.inputs.of(kind).count())
            .sum::<usize>()
    };
    station.inputs.0.len() < MOST_BOXES && KINDS.iter().any(|&kind| count(kind) < most(kind))
}
