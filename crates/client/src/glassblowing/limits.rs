//! What each input box takes, all carried (the server's rule): Sand, Lime,
//! a flux (Ash, Soda or a Lead ingot), a colourant (or a Gold ingot for
//! ruby) and glass stock (cullet in a melt, the gather in a blowing). On the
//! whole row at most three stacks of Sand and of Lime, one flux, one
//! colourant and four pieces of glass; at most `MOST_BOXES` a step. Which
//! goes with which steps is the rules' to say
//! (`Inventory::check_glassblowing`), shown beside the steps.

use shared::glassblowing::Flux;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::material::Material;
use shared::stock::Stock;

use super::bench::{Kind, Station};
use crate::craft_panel::Refusal;

/// The most boxes a step shows.
pub(super) const MOST_BOXES: usize = 6;

/// Every kind of box.
const KINDS: [Kind; 5] = [
    Kind::Sand,
    Kind::Lime,
    Kind::Flux,
    Kind::Colourant,
    Kind::Glass,
];

/// The most of each kind on the whole row.
fn most(kind: Kind) -> usize {
    match kind {
        Kind::Sand | Kind::Lime => 3,
        Kind::Glass => 4,
        Kind::Flux | Kind::Colourant => 1,
    }
}

/// What a box takes, and how to empty or move a filled one.
pub(super) fn tip(filled: bool) -> String {
    let takes = "With the Glass Pot: Sand, Lime, a flux (Ash, Soda or a Lead ingot), \
        cullet (glass) and a colourant (or a Gold ingot for ruby). Blowing: a piece of \
        glass to gather from; all carried";
    match filled {
        true => format!("{takes}. Click to take it out, or drag it to another box."),
        false => format!("{takes}."),
    }
}

/// The stack `id`, carried (not in the bin).
pub(super) fn to_hand(carried: &Inventory, id: Id) -> Option<&Item> {
    carried.carried_piece(id)
}

/// Whether an item is an ingot of `metal`.
fn ingot_of(item: &Item, metal: Material) -> bool {
    (item.stock()).is_some_and(|stock| stock.stock == Stock::Ingot && stock.material == metal)
}

/// What `id` counts as in a box, or why it can't go in one.
pub(super) fn kind_of(carried: &Inventory, id: Id) -> Result<Kind, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let item = to_hand(carried, id).ok_or("Pick it up first")?;
    match item.kind {
        ItemKind::Sand => return Ok(Kind::Sand),
        ItemKind::Lime => return Ok(Kind::Lime),
        ItemKind::Colourant => return Ok(Kind::Colourant),
        _ => {}
    }
    if Flux::of(item).is_some() {
        return Ok(Kind::Flux);
    }
    if ingot_of(item, Material::Gold) {
        return Ok(Kind::Colourant);
    }
    if item
        .stock()
        .is_some_and(|stock| stock.stock == Stock::Glass)
    {
        return Ok(Kind::Glass);
    }
    Err("Only Sand, Lime, Ash, Soda, a Lead or Gold ingot, a colourant or glass")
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
                Kind::Sand => "Three stacks of Sand at most",
                Kind::Lime => "Three stacks of Lime at most",
                Kind::Flux => "One flux",
                Kind::Colourant => "One colourant",
                Kind::Glass => "Four pieces of glass at most",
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
