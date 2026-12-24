//! What each input box takes, all carried (the server's rule but for the
//! abrasive, which may also lie in a Lapidary Wheel's storage): an ingot,
//! a blank, a rough gem or a ring or necklace to reset (what a row works:
//! one to a row, in that row's steps before the join), a leather cord (the
//! top row's piece, with no steps of its own: in the join's box),
//! cut stones to set, an abrasive (in the Lap's step) and a bottle of a
//! potion (in a Burnisher's). At most `MOST_BOXES` a step, `MOST_GEMS` cut
//! stones. Which goes with which steps is the rules' to say
//! (`Inventory::check_jewellery`), shown beside the steps.

use shared::craft::Quench;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::jewellery::{Row, Tool, is_cord, is_cut};

use super::bench::{Kind, Station};
use crate::craft_panel::Refusal;

/// The most boxes a step shows.
pub(super) const MOST_BOXES: usize = 6;

/// The most cut stones on the whole process.
pub(super) const MOST_GEMS: usize = 8;

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool) -> String {
    let takes = "An ingot, a blank, a rough gem or a ring or necklace (one a row, \
        worked by its steps); a leather cord at the join; cut stones to set; an abrasive at the Lap; a \
        potion at a Burnisher";
    match filled {
        true => format!("{takes}. Click to take it out, or drag it to another box."),
        false => format!("{takes}."),
    }
}

/// The stack `id`, carried (not in the bin), or lying in the Lapidary
/// Wheel's storage (`storage`).
pub(super) fn to_hand<'a>(carried: &'a Inventory, storage: &'a [Item], id: Id) -> Option<&'a Item> {
    (carried.carried_piece(id)).or_else(|| storage.iter().find(|item| item.id == id))
}

/// What `id` counts as in a box, or why it can't go in one.
pub(super) fn kind_of(carried: &Inventory, storage: &[Item], id: Id) -> Result<Kind, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let item = to_hand(carried, storage, id).ok_or("Pick it up first")?;
    let stored = carried.carried_piece(id).is_none();
    let kind = match item.kind {
        ItemKind::Abrasive => return Ok(Kind::Abrasive),
        _ if stored => return Err("Only an abrasive can be used from the wheel's storage"),
        ItemKind::Ingot => Kind::Metal,
        ItemKind::WorkPiece if item.work().is_some_and(|work| work.jewel.is_some()) => Kind::Blank,
        ItemKind::WorkPiece => return Err("Only a jewellery blank"),
        ItemKind::Gem if is_cut(item) => Kind::Gem,
        ItemKind::Gem => Kind::Rough,
        ItemKind::Ring | ItemKind::Necklace => Kind::Piece,
        _ if is_cord(item) => Kind::Cord,
        _ => match Quench::of(item) {
            Some(Quench::Potion(_)) => Kind::Potion,
            _ => {
                return Err("Only an ingot, a blank, a leather cord, a gem, a ring or \
                    necklace, an abrasive or a potion");
            }
        },
    };
    Ok(kind)
}

/// Whether a step keeps to its boxes: few enough, what a row works only
/// in a row's own steps, an abrasive only at the Lap, a potion only at a
/// Burnisher.
pub(super) fn station_ok(station: &Station) -> Result<(), Refusal> {
    if station.inputs.0.len() > MOST_BOXES {
        return Err("No room for more in this step");
    }
    for input in &station.inputs.0 {
        match input.kind {
            Kind::Cord if station.row != Row::Join => {
                return Err("A cord needs no work: put it in the step that joins the rows");
            }
            Kind::Cord => {}
            kind if kind.is_piece() && station.row == Row::Join => {
                return Err("The join works the rows' pieces: put this in a row's own steps");
            }
            Kind::Abrasive if station.tool != Tool::Lap => {
                return Err("Only the Lap takes an abrasive");
            }
            Kind::Potion if station.tool != Tool::Burnisher => {
                return Err("Only a Burnisher takes a potion, as the last step");
            }
            _ => {}
        }
    }
    Ok(())
}

/// Whether the whole process keeps to its limits, and a stack is in one
/// box: one piece a row (none after the join), one abrasive, one potion.
pub(super) fn bench_ok(steps: &[Station]) -> Result<(), Refusal> {
    let mut seen: Vec<Id> = Vec::new();
    let (mut pieces, mut gems, mut abrasives, mut potions) = ([0usize; 2], 0, 0, 0);
    let mut joined = false;
    for station in steps {
        station_ok(station)?;
        joined |= station.row == Row::Join;
        for input in &station.inputs.0 {
            if seen.contains(&input.id) {
                return Err("Already in another box");
            }
            seen.push(input.id);
            match input.kind {
                // `station_ok` has it in the join.
                Kind::Cord => pieces[0] += 1,
                kind if kind.is_piece() && joined => {
                    return Err("After the join the steps work the joined piece");
                }
                kind if kind.is_piece() => pieces[usize::from(station.row == Row::Bottom)] += 1,
                Kind::Gem => gems += 1,
                Kind::Abrasive => abrasives += 1,
                _ => potions += 1,
            }
        }
    }
    match () {
        _ if pieces.iter().any(|&n| n > 1) => Err("One piece a row: the row works it"),
        _ if gems > MOST_GEMS => Err("Eight stones at most"),
        _ if abrasives > 1 => Err("One abrasive"),
        _ if potions > 1 => Err("One potion"),
        _ => Ok(()),
    }
}

/// Whether a step shows an empty box for more.
pub(super) fn has_room(station: &Station) -> bool {
    station.inputs.0.len() < MOST_BOXES
}
