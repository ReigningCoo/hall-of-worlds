//! Where `gear_move` takes things from and puts them: a hireling's gear,
//! what the client carries and a chest or wardrobe in their own room.

use shared::companion::{CompanionRefusal, GridSpot};
use shared::furniture::{Furniture, Held};
use shared::id::Id;
use shared::item::{Inventory, Item, StackLimits};
use shared::wear::WearAt;

use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::give::give;
use crate::ids::new_id;
use crate::sites::{HeldHere, settle_held};

/// `item` into `gear`: worn (what is in the way into its pack) and locked
/// on, or into its pack.
pub(super) fn put_on(gear: &mut Inventory, item: Item, wear: bool) -> Result<(), CompanionRefusal> {
    let limits = StackLimits::default();
    if !wear {
        return (gear.give(item, limits, &mut new_id)).map_err(|_| CompanionRefusal::NoRoomThere);
    }
    let id = item.id;
    let worn = gear.wear_new_swapping_at(item, WearAt::Usual, false, limits);
    worn.map_err(|_| CompanionRefusal::CantWear)?;
    gear.set_locked(id, true);
    Ok(())
}

/// The client's carried `item` let go of, as onto a bench: whole.
pub(super) fn from_carried(
    client: &mut Client,
    world: &ServerWorld,
    item: Id,
) -> Result<Item, CompanionRefusal> {
    let tick = world.action_clock.ticks();
    let letting_go = |after: &mut Inventory| drop(after.hand_over(item));
    if !client.may_take_off(item) || !client.change_allowed(letting_go, tick) {
        return Err(CompanionRefusal::NotYours);
    }
    let given = client.inventory.hand_over(item);
    client.update_speed(tick);
    given.ok_or(CompanionRefusal::NotYours)
}

/// `item` into what the client carries, at `spot` if it fits there, else
/// wherever it goes (or onto the ground).
pub(super) fn into_carried(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Item,
    spot: Option<GridSpot>,
) {
    let item = match spot {
        Some(GridSpot {
            holder,
            x,
            y,
            rotation,
        }) => match client.inventory.check_add(&item, holder, x, y, rotation) {
            Ok(()) => {
                let _ = client.inventory.add(item, holder, x, y, rotation);
                client.update_speed(world.action_clock.ticks());
                return;
            }
            Err(_) => item,
        },
        None => item,
    };
    give(client, world, item);
}

/// The chest or wardrobe at `at` in the client's own room, as it is now.
pub(super) fn own_chest(
    client: &Client,
    world: &mut ServerWorld,
    at: (i64, i64),
) -> Result<(HeldHere, shared::chest::Stored), CompanionRefusal> {
    let visit = client.visit.as_ref().ok_or(CompanionRefusal::NotInRoom)?;
    let here = visit
        .held_at(at.0, at.1)
        .ok_or(CompanionRefusal::NoRoomThere)?;
    let storage = matches!(
        here.piece.furniture,
        Furniture::Chest { .. } | Furniture::Wardrobe { .. }
    );
    if !storage || visit.own_room_at(at.0, at.1).is_none() || !here.in_reach(visit.spot()) {
        return Err(CompanionRefusal::NoRoomThere);
    }
    let celsius = world.habitat_at(client.world_position()).celsius;
    match settle_held(world, here.key, here.holder, celsius) {
        Held::Store(stored) => Ok((here, stored)),
        _ => Err(CompanionRefusal::NoRoomThere),
    }
}
