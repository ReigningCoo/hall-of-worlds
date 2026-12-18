//! What lies on the ground of a site's levels: bags anywhere, dropped by
//! players (or left by the dead), to be picked up by anyone within reach of
//! them (`shared::ground::in_reach`). Never on the world map. Kept in
//! `LevelSave::ground`, so everyone on a level shares it.

use bevy::prelude::*;
use shared::energy::handling_cost;
use shared::id::Id;
use shared::item::{Holder, Item, Rotation};
use shared::protocol::Busy;
use shared::wear::WearAt;

use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;

mod bags;
mod eat;
mod loot;
mod pour;
mod reach;
mod shield;
mod take;
mod tell;

pub(crate) use bags::{drop_at, lay_at, put_down};
use bags::{leave_on_ground, lying, standing_at, take_up};
pub(crate) use eat::{food_lying, take_food, take_one_lying};
pub(crate) use pour::{lying_stack, replace_lying, take_top_lying};
pub(crate) use reach::Reach;
pub(crate) use shield::{ShieldMove, land as land_shield, placed_on};
pub(crate) use take::take_lying;
use tell::InReach;
pub(crate) use tell::sync;

/// Something a client asked to do with the ground, in turn with its steps: where the
/// player is decides what it means.
#[derive(Clone, Debug)]
pub(crate) enum GroundAction {
    Drop {
        item: Id,
        /// Part of a stack, lifted out when it is dropped.
        part: Option<StackPart>,
    },
    Take {
        item: Id,
        to: Holder,
        x: u8,
        y: u8,
        rotation: Rotation,
    },
    Stack {
        item: Id,
        onto: Id,
    },
    Wear {
        item: Id,
        at: WearAt,
    },
    Bin {
        item: Id,
    },
}

/// Part of a carried stack, to be lifted out on its own when its turn comes.
#[derive(Clone, Debug)]
pub(crate) enum StackPart {
    /// The stack and some of its items, a group from a mixed one (`FromStack`).
    Group(Id, Vec<Id>),
    /// The stack and how many from its top (`PartOfStack`): new, for a counted one.
    Count(Id, u32),
}

/// What a client was last told about the ground in its reach.
#[derive(Default)]
pub(crate) struct GroundTold {
    /// The bags in reach and what was in them. `None` if there were none.
    reached: Option<InReach>,
    /// It guessed at something the server has now answered: it needs telling again,
    /// even if nothing changed.
    pub(crate) again: bool,
    /// It has been told the bags its character remembers on this map.
    bags_told: bool,
    /// The level and bodies it was last told of (`corpses::sync`).
    pub(crate) corpses: Option<((crate::storage::SiteId, u32), Vec<crate::corpses::ToldBody>)>,
    /// The blood it was last told of (`blood::sync`).
    pub(crate) blood: crate::blood::BloodTold,
    /// The traps it was last told it knows (`sites::traps::keep_known_traps`).
    pub(crate) traps: crate::sites::traps::TrapsTold,
    /// Dev tools' Show Puzzle Parts: told every puzzle part on this map,
    /// seen or not (`sites::traps::known_parts`).
    pub(crate) show_parts: bool,
}

/// Moves something carried to the ground by the player: what it cost.
fn dropped(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
    part: Option<StackPart>,
) -> Result<u32, &'static str> {
    standing_at(client).ok_or("not in a site")?;
    // Part of a stack: see `connections::stack_parts`.
    let item = match part {
        Some(StackPart::Group(stack, items)) => {
            client.inventory.lift_group(stack, &items);
            item
        }
        Some(StackPart::Count(stack, count)) => client
            .inventory
            .lift_count(stack, count, &mut new_id)
            .ok_or("no such part of a stack")?,
        None => {
            client.inventory.lift_part(item);
            item
        }
    };
    if !client.may_take_off(item) {
        return Err("it won't come off");
    }
    let cost = client.inventory.put_down_cost(item);
    let tick = world.action_clock.ticks();
    let dropping = |after: &mut shared::item::Inventory| drop(after.hand_over(item));
    if !client.change_allowed(dropping, tick) {
        return Err("its Strength is needed");
    }
    let item = client
        .inventory
        .hand_over(item)
        .ok_or("can't put that down")?;
    // The client asks first: `put_down` destroys quest items.
    if item.holds_quest_item() {
        info!(
            "{} destroyed quest items with {:?}",
            client.in_log(),
            item.id
        );
    }
    put_down(client, world, item);
    Ok(cost)
}

/// Does what was asked: setting a shield down or taking one up begins a
/// wind-up (`shield.rs`), the rest is done at once. Whether the client is
/// still there, and what it cost, which is nothing if it was refused.
/// Anything refused is put right by the answers.
pub(crate) fn act(
    client: &mut Client,
    world: &mut ServerWorld,
    action: GroundAction,
) -> (bool, u32) {
    if let Some(begun) = shield::begin(client, world, &action) {
        return begun;
    }
    let (stayed, done) = act_now(client, world, action);
    (stayed, done.unwrap_or(0))
}

/// Does what was asked now: whether the client is still there, and what it
/// cost if it was done.
fn act_now(
    client: &mut Client,
    world: &mut ServerWorld,
    action: GroundAction,
) -> (bool, Option<u32>) {
    // The player's own quest item: taking it in any way finds it.
    let taking = match action {
        GroundAction::Drop { .. } => None,
        GroundAction::Take { item, .. }
        | GroundAction::Stack { item, .. }
        | GroundAction::Wear { item, .. }
        | GroundAction::Bin { item } => Some(item),
    };
    let coins_before = client.inventory.coins_carried();
    let find = (taking.zip(bags::standing_at(client)))
        .and_then(|(item, (.., at))| bags::own_find(client, world, item, at));
    // A knocked-out hireling's gear, lifted onto the ground for this.
    let looted = taking.and_then(|item| Some((item, loot::lift(client, world, item)?)));
    let from_loot = looted.is_some();
    let done = match action {
        GroundAction::Drop { item, ref part } => dropped(client, world, item, part.clone()),
        GroundAction::Take {
            item,
            to,
            x,
            y,
            rotation,
        } => lying(client, world, item).and_then(|found| {
            // A shield standing there is taken up (`shield.rs`).
            let found = found.placed(None);
            let grams = found.total_weight();
            client
                .inventory
                .add(found, to, x, y, rotation)
                .map_err(|_| "it can't go there")?;
            take_up(client, world, item);
            Ok(handling_cost(grams))
        }),
        GroundAction::Stack { item, onto } => lying(client, world, item).and_then(|found| {
            let stacks = world.stacks;
            let rest = client
                .inventory
                .add_to_stack(found.clone(), onto, stacks, &mut new_id)
                .map_err(|_| "it can't go on that")?;
            let left = rest.as_ref().map_or(0, Item::total_weight);
            leave_on_ground(client, world, item, rest);
            Ok(handling_cost(found.total_weight() - left))
        }),
        GroundAction::Wear { item, at } => lying(client, world, item).and_then(|found| {
            let mut found = found.placed(None);
            // Only the top of a stack goes on: the rest stays on the ground.
            let top = found.take_top(&mut new_id);
            let rest = top.is_some().then(|| found.clone());
            let wearing = top.unwrap_or(found);
            let grams = wearing.total_weight();
            // What is in its way comes off, or the player is told why not.
            let dressing = client
                .put_on_new(wearing, at, world.stacks, world.action_clock.ticks())
                .map_err(|_| "it can't go on")?;
            leave_on_ground(client, world, item, rest);
            Ok(dressing + handling_cost(grams))
        }),
        GroundAction::Bin { item } => lying(client, world, item).map(|found| {
            client.inventory.to_bin_new(found);
            take_up(client, world, item);
            0
        }),
    };
    if let Some((item, lifted)) = looted
        && !loot::settle(client, world, item, lifted, done.is_ok())
    {
        return (false, done.ok());
    }
    let cost = match done {
        Ok(cost) => {
            client.unsaved = true;
            if let Some(find) = find {
                crate::quests::picked_up(client, world, find.quest);
            }
            // Coins picked up give hirelings with them their share (PR 11).
            let picked = client
                .inventory
                .coins_carried()
                .saturating_sub(coins_before);
            if taking.is_some()
                && !from_loot
                && picked > 0
                && !crate::companions::picked_up(client, world, picked)
            {
                return (false, Some(cost));
            }
            // Taken off the ground: a crouch for everyone to see, the taking
            // already done.
            if taking.is_some() {
                client.tell_busy(Busy::PickUp, Busy::PICK_UP_TICKS);
            }
            Some(cost)
        }
        Err(why) => {
            warn!("Refused {action:?}: {why}");
            None
        }
    };
    client.update_speed(world.action_clock.ticks());
    client.ground_told.again = true;
    let sent = client.send_inventory();
    (sent, cost)
}

#[cfg(test)]
mod tests;
