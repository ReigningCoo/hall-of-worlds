//! What each input box takes, all carried (the server's rule): clay stock
//! and Sand or Grog to form; a Greenware pot, a glaze (a pot of glaze, Ash
//! or Salt) and a colourant to fire. On the whole row at most one of each,
//! and one temper; at most `MOST_BOXES` a step. Which goes with which steps
//! is the rules' to say (`Inventory::check_pottery`), shown beside them.

use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::lang::{Args, Lang};
use shared::stock::Stock;

use super::bench::{Kind, Station};
use crate::common::written;
use crate::craft_panel::Refusal;

/// The most boxes a step shows: a Greenware pot, a glaze and a colourant.
pub(super) const MOST_BOXES: usize = 3;

/// Every kind of box.
const KINDS: [Kind; 6] = [
    Kind::Clay,
    Kind::Sand,
    Kind::Grog,
    Kind::Greenware,
    Kind::Glaze,
    Kind::Colourant,
];

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool, lang: &Lang) -> String {
    let id = match filled {
        true => "pottery-box-filled",
        false => "pottery-box",
    };
    written(lang.render(id, &Args::new()))
}

/// The stack `id`, carried (not in the bin).
pub(super) fn to_hand(carried: &Inventory, id: Id) -> Option<&Item> {
    carried.carried_piece(id)
}

/// What `item` counts as in a box, if anything.
pub(super) fn kind_of_item(item: &Item) -> Option<Kind> {
    if item.stock().is_some_and(|stock| stock.stock == Stock::Clay) {
        return Some(Kind::Clay);
    }
    if item.work().is_some_and(|work| work.is_greenware()) {
        return Some(Kind::Greenware);
    }
    match item.kind {
        ItemKind::Sand => Some(Kind::Sand),
        ItemKind::Grog => Some(Kind::Grog),
        ItemKind::Glaze | ItemKind::Ash | ItemKind::Salt => Some(Kind::Glaze),
        ItemKind::Colourant => Some(Kind::Colourant),
        _ => None,
    }
}

/// What `id` counts as in a box, or why it can't go in one.
pub(super) fn kind_of(carried: &Inventory, id: Id) -> Result<Kind, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let item = to_hand(carried, id).ok_or("Pick it up first")?;
    kind_of_item(item).ok_or(
        "Only clay, Sand or Grog, Greenware, a glaze (a pot of glaze, Ash or Salt) or a \
        colourant",
    )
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
    if counts[Kind::Sand as usize] + counts[Kind::Grog as usize] > 1 {
        return Err("One temper: Sand or Grog");
    }
    for kind in KINDS {
        if counts[kind as usize] > 1 {
            return Err(match kind {
                Kind::Clay => "One lump of clay at a time",
                Kind::Greenware => "One Greenware pot at a time",
                Kind::Glaze => "One glaze at a time",
                Kind::Colourant => "One colourant at a time",
                Kind::Sand | Kind::Grog => "One temper: Sand or Grog",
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
    station.inputs.0.len() < MOST_BOXES && KINDS.iter().any(|&kind| count(kind) < 1)
}
