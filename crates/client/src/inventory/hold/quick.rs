//! Quick moves (owner, 2026-11-17): a right-click (by touch, a double tap) on
//! an item not held sends it to "the other side", if it can go. Where that is,
//! without Bevy: the doing is `hold_items::quick`, the same as letting go there.

use shared::id::Id;
use shared::item::{Holder, Inventory, Item, MoveRefused, Rotation, StackLimits};
use shared::wear::WearAt;

use super::{Held, Target};
use crate::common::{Benches, GROUND};

/// What was right-clicked.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::inventory) enum QuickFrom {
    /// Something carried, by its id.
    Carried(Id),
    /// Something on the ground (`common::GROUND`'s stock).
    Ground(Box<Item>),
    /// Something in the open panel of a chest, or any furniture holding
    /// things, by the panel's id (`common::Benches::id_of`).
    Bench { with: Id, item: Box<Item> },
    /// Something in another grid that isn't carried (a trade window's: its
    /// sides or a shop's stock), by whose grid it is in: `hold_items::trade`
    /// moves it in or out of the trade, or nothing happens.
    Stock { with: Id, item: Id },
}

impl QuickFrom {
    /// Something in a grid that isn't carried: the ground's, furniture's or
    /// another.
    pub(in crate::inventory) fn stock(with: Id, item: &Item) -> Self {
        let whole = || Box::new(item.clone());
        match with {
            _ if with == GROUND => Self::Ground(whole()),
            _ if Benches::at_of(with).is_some() => Self::Bench {
                with,
                item: whole(),
            },
            _ => Self::Stock {
                with,
                item: item.id,
            },
        }
    }
}

/// Why it can't go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::inventory) enum QuickRefused {
    /// The inventory's rules say no.
    Move(MoveRefused),
    /// There is no ground here to drop it on (the world map).
    NoGround,
}

impl QuickRefused {
    /// The red line's words.
    pub(in crate::inventory) fn words(self) -> String {
        match self {
            QuickRefused::Move(why) => super::super::bag_slots::explain_move(why),
            QuickRefused::NoGround => "There is no ground here to put it on.".into(),
        }
    }
}

/// Where a quick move of this would go, as a hold and a drop there would do it.
/// `None` when nothing happens at all (something worn or in the bin).
///
/// - From the ground: into the own grid (or a tied holder that takes it first, a
///   keyring for keys: `Inventory::route_for`), on the first stack it all fits
///   on, or else the first place it fits (as `Inventory::give`); with no room
///   there, onto the body, if it can be worn.
/// - From the own grid (or a bag tied to the belt, part of it): into the bag
///   panel opened or raised last (`open_bags`, the last is the latest) that it
///   may go in, the same way; with no bag panel open, onto the ground, as on the
///   Drop icon. A chest's panel, or any furniture's holding things
///   (`common::Benches::id_of`), counts as a bag's, and is the last of
///   `open_bags` while open.
/// - From a chest: into the own grid, as from the ground.
/// - From any other bag (a tied holder, a keyring, too): into the own grid (or
///   another holder), the same way.
///
/// Before that, for something carried (owner, 2026-12-21): something worn
/// comes off into the own grid; a belt item not tied goes on the belt
/// (`bag_slots::belt_place`: a free slot, or in place of a worse one of its
/// kind), else moves as anything does (owner: a bag that can't go on opens on
/// a double press instead, `hold_items/press.rs`); and anything that can be
/// worn goes on, as let go on the clothes, if it can.
pub(in crate::inventory) fn quick_target(
    inventory: &Inventory,
    from: &QuickFrom,
    open_bags: &[Id],
    limits: StackLimits,
    (has_ground, god): (bool, bool),
) -> Option<Result<(Held, Target), QuickRefused>> {
    let id = match from {
        QuickFrom::Ground(item) => {
            let kept = into_new(inventory, item, limits);
            return Some(kept.or_else(|why| onto_body(inventory, item, god, limits).ok_or(why)));
        }
        QuickFrom::Bench { item, .. } => return Some(into_new(inventory, item, limits)),
        QuickFrom::Carried(id) => *id,
        QuickFrom::Stock { .. } => return None,
    };
    if inventory.in_bin(id) {
        return None;
    }
    if let Some(worn) = inventory.worn.iter().find(|worn| worn.id == id) {
        // Taken off into the own grid, as dragged there.
        return Some(into_carried(inventory, worn, Holder::Inventory, limits));
    }
    let (holder, placed) = inventory.placed(id)?;
    let item = &placed.item;
    if let Some(first) = before_moving(inventory, item, god, limits) {
        return Some(first);
    }
    let in_own_grid = match holder {
        Holder::Inventory => true,
        // A tied bag's inside is the own grid's end; a holder's isn't.
        Holder::Inside(bag) => inventory.adds_to_grid(bag),
    };
    if !in_own_grid {
        // Keys go on a tied keyring first (`Inventory::route_for`), unless
        // that is where they are.
        let holder = match inventory.route_for(item, limits) {
            routed if routed == holder => Holder::Inventory,
            routed => routed,
        };
        return Some(into_carried(inventory, item, holder, limits));
    }
    if let Some(&chest) = open_bags.last().filter(|&&id| Benches::at_of(id).is_some()) {
        // The server finds it a place, or refuses it.
        return Some(Ok((held(id), Target::Someone(chest))));
    }
    // Not into itself, or anything in it.
    let bag = open_bags.iter().rev().copied().find(|&bag| {
        let into_itself = inventory.check_move(id, Holder::Inside(bag), 0, 0, Rotation::None)
            == Err(MoveRefused::IntoItself);
        !into_itself && !inventory.in_bin(bag) && inventory.find(bag).is_some()
    });
    match bag {
        Some(bag) => Some(into_carried(inventory, item, Holder::Inside(bag), limits)),
        None if has_ground => Some(Ok((held(id), Target::Drop { allowed: true }))),
        None => Some(Err(QuickRefused::NoGround)),
    }
}

/// What comes before moving something carried: tying a belt item to the belt,
/// or wearing it. `None` to move it as usual.
fn before_moving(
    inventory: &Inventory,
    item: &Item,
    god: bool,
    limits: StackLimits,
) -> Option<Result<(Held, Target), QuickRefused>> {
    let id = item.id;
    // (With no belt worn, a pouch is moved as any bag is.)
    let belt = inventory.slots_for(shared::item::hangs_from_belt(item)) > 0;
    if belt && super::super::bag_slots::ties_to_belt(item) && !inventory.is_tied(id) {
        // (No room, nothing worse there, or a bag that isn't empty: moved as
        // anything is.)
        if let Ok(slot) = super::super::bag_slots::belt_place(inventory, id) {
            let aim = Target::BagSlot {
                slot,
                allowed: true,
            };
            return Some(Ok((held(id), aim)));
        }
    }
    // Only what surely goes on: anything else moves instead.
    let at = WearAt::Usual;
    let worn = super::super::wear_note::try_wearing(inventory, (id, None), at, god, limits);
    worn.is_ok()
        .then(|| Ok((held(id), Target::Body { allowed: true, at })))
}

/// Holding it by its first cell, unturned.
fn held(id: Id) -> Held {
    Held {
        id,
        rotation: Rotation::None,
        grip: (0, 0),
    }
}

/// A carried item into this grid: its first stack it all fits on, or its first
/// free place.
fn into_carried(
    inventory: &Inventory,
    item: &Item,
    holder: Holder,
    limits: StackLimits,
) -> Result<(Held, Target), QuickRefused> {
    let id = item.id;
    if let Some(onto) = inventory
        .first_stack_for(item, holder, limits)
        .filter(|&onto| onto != id)
    {
        let aim = Target::Stack {
            onto,
            allowed: true,
        };
        return Ok((held(id), aim));
    }
    let Some((x, y, rotation)) = inventory.first_place_for(id, holder, Rotation::None) else {
        let why = inventory.check_move(id, holder, 0, 0, Rotation::None).err();
        return Err(QuickRefused::Move(why.unwrap_or(MoveRefused::NoRoom)));
    };
    let held = Held {
        rotation,
        ..held(id)
    };
    let aim = Target::Cells {
        holder,
        x: x as i32,
        y: y as i32,
        allowed: true,
    };
    Ok((held, aim))
}

/// Something not carried put straight on, as let go on the clothes: `None` if it
/// can't be.
fn onto_body(
    inventory: &Inventory,
    item: &Item,
    god: bool,
    limits: StackLimits,
) -> Option<(Held, Target)> {
    let at = WearAt::Usual;
    let new = (item.id, Some(item));
    super::super::wear_note::try_wearing(inventory, new, at, god, limits).ok()?;
    Some((held(item.id), Target::Body { allowed: true, at }))
}

/// Something not carried into the own grid, the same way.
fn into_new(
    inventory: &Inventory,
    item: &Item,
    limits: StackLimits,
) -> Result<(Held, Target), QuickRefused> {
    let id = item.id;
    // Keys go on a tied keyring first, as the server's `give` does.
    let holder = inventory.route_for(item, limits);
    if let Some(onto) = inventory.first_stack_for(item, holder, limits) {
        let aim = Target::Stack {
            onto,
            allowed: true,
        };
        return Ok((held(id), aim));
    }
    let Some((x, y, rotation)) = inventory.first_place_for_new(item, holder, Rotation::None) else {
        let why = inventory
            .check_add(item, holder, 0, 0, Rotation::None)
            .err();
        return Err(QuickRefused::Move(why.unwrap_or(MoveRefused::NoRoom)));
    };
    let held = Held {
        rotation,
        ..held(id)
    };
    let aim = Target::Cells {
        holder,
        x: x as i32,
        y: y as i32,
        allowed: true,
    };
    Ok((held, aim))
}

#[cfg(test)]
mod tests;
