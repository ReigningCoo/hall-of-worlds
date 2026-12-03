//! What each input box takes, all carried (the server's rule): a hide and
//! what goes in with it to tan; leather stock, thread or a sinew, buckles
//! and rivets, a bottle of water to harden at the Last and a bottle of oil
//! or a potion to finish with. On the whole row at most one hide, four
//! things going in with it, four pieces of leather, one thread, three
//! stacks of buckles and rivets, one bottle of water and one finish; at most
//! `MOST_BOXES` a step. Which goes with which steps is the rules' to say
//! (`Inventory::check_leatherwork`), shown beside the steps.

use shared::craft::Quench;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::leatherwork::{leather_of, thread_grams};
use shared::tanning::{Agent, TanHide};

use super::bench::{Kind, Station};
use crate::craft_panel::Refusal;

/// The most boxes a step shows: a hide and four things to tan it in.
pub(super) const MOST_BOXES: usize = 6;

/// Every kind of box.
const KINDS: [Kind; 7] = [
    Kind::Hide,
    Kind::Agent,
    Kind::Leather,
    Kind::Thread,
    Kind::Metal,
    Kind::Water,
    Kind::Finish,
];

/// The most of each kind on the whole row.
fn most(kind: Kind) -> usize {
    match kind {
        Kind::Agent | Kind::Leather => 4,
        Kind::Metal => 3,
        Kind::Hide | Kind::Thread | Kind::Water | Kind::Finish => 1,
    }
}

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool) -> String {
    let takes = "With the Vat: a hide and what tans it (bark, alum, salt, flour, an \
        egg, ash, a brain, fat or oil). With tools: leather, thread or a sinew, buckles \
        and rivets, a bottle of water to harden at the Last, and oil or a potion to \
        finish with the Stamps; all carried";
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
    if TanHide::of(item).is_some() {
        return Ok(Kind::Hide);
    }
    if leather_of(item).is_some() {
        return Ok(Kind::Leather);
    }
    if thread_grams(item).is_some() {
        return Ok(Kind::Thread);
    }
    if matches!(item.kind, ItemKind::Buckle | ItemKind::Rivets) {
        return Ok(Kind::Metal);
    }
    match Quench::of(item) {
        Some(Quench::Water) => return Ok(Kind::Water),
        // Oil finishes, or tans with a hide: the Vat's order takes it too.
        Some(Quench::Oil | Quench::Potion(_)) => return Ok(Kind::Finish),
        _ => {}
    }
    match Agent::of(item) {
        Some(_) => Ok(Kind::Agent),
        None => Err(
            "Only a hide and what tans it, leather, thread or a sinew, buckles, \
            rivets, a bottle of water, oil or a potion",
        ),
    }
}

/// Whether a step keeps to its boxes.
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
                Kind::Hide => "One hide at a time",
                Kind::Agent => "Four things to tan in at most",
                Kind::Leather => "Four pieces of leather at most",
                Kind::Thread => "One thread or sinew",
                Kind::Metal => "Three stacks of buckles and rivets at most",
                Kind::Water => "One bottle of water",
                Kind::Finish => "One bottle to finish with",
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
