//! What comes back to its thrower (ranged weapons plan PR 7): a boomerang
//! that fell short flies back to where it was thrown from (`at_end`), and
//! anything on a line (a net, a lasso, a harpoon) is pulled in from where it
//! stopped or let go, if the thrower is still on the level within the line's
//! reach (`ranged::line_units`). Coming back it meets nobody; arriving, a
//! boomerang is caught by a roll (`ranged::catch_per_mille`) if the thrower
//! is near, a line's end always, into their hands if they are free, else
//! their pack. Anything not taken lies where it arrived.

use shared::item::Item;
use shared::protocol::ShotNews;
use shared::ranged::{
    Flight, HeldLauncher, PULL_UNITS_PER_SECOND, catch_per_mille, line_units, returns,
};
use shared::rng::Seed;
use shared::spot::{CELL_SPAN, Spot};

use super::fly::Present;
use super::seen::tell_watching;
use super::stop::drop_left;
use super::{InFlight, Way};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::one_map;
use crate::ids::new_id;

/// How near a boomerang must come back to its thrower to be caught, in units.
const CATCH_UNITS: u64 = CELL_SPAN as u64 * 3 / 2;

/// `shot` flies `flight` back from `tick`, told again to those who see it and
/// those who saw it leave.
pub(super) fn turn_back(shot: &mut InFlight, flight: Flight, tick: u64) {
    shot.flight = flight;
    shot.way = Way::Back;
    shot.launched = tick;
    shot.along = 0;
    shot.told = false;
}

/// Where `client` stands if they are still on the map `shot` flies on (in the
/// wilderness, whichever live area it is over).
pub(super) fn thrower_at(client: &Client, world: &ServerWorld, shot: &InFlight) -> Option<Spot> {
    let here = !client.gone
        && client.world == shot.world
        && (client.visit.as_ref()).is_some_and(|visit| one_map(visit.population(), shot.place));
    here.then(|| client.body(world))
        .flatten()
        .map(|body| body.at)
}

/// Pulls `shot`, stopped at `at`, back on its line to `thrower` if it is on
/// one and they are within its reach: whether it is.
pub(super) fn pull_in(
    thrower: &Client,
    world: &ServerWorld,
    shot: &mut InFlight,
    at: Spot,
) -> bool {
    let Some(reach) = line_units(&shot.item) else {
        return false;
    };
    let Some(to) = thrower_at(thrower, world, shot).filter(|to| to.distance(at) <= reach) else {
        return false;
    };
    let flight = Flight::straight(at, to, shot.flight.height, PULL_UNITS_PER_SECOND);
    turn_back(shot, flight, world.action_clock.ticks());
    true
}

/// `shot` came back to the end of its way: caught or taken in by client `i`,
/// or left lying there.
pub(super) fn arrive(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    shot: &mut InFlight,
    present: &Present,
) {
    let end = shot.flight.to;
    let reach = line_units(&shot.item).unwrap_or(CATCH_UNITS);
    let near = thrower_at(&clients[i], world, shot).filter(|at| at.distance(end) <= reach);
    let caught = near.is_some() && (!returns(&shot.item) || catches(&clients[i], shot));
    let kept = match near.filter(|_| caught) {
        Some(_) => receive(&mut clients[i], world, shot.item.clone()),
        None => Some(shot.item.clone()),
    };
    let at = near.unwrap_or(end);
    let left = kept.is_some();
    if let Some(item) = kept {
        drop_left(world, shot, at, item);
    }
    let on = (caught && !left).then_some(shot.id.shooter);
    let news = ShotNews::Landed {
        id: shot.id,
        at,
        on,
        left,
    };
    tell_watching(clients, present, shot, news);
}

/// Whether `client` catches the boomerang `shot` coming back: a roll on its
/// skill and their Agility, from the tick it left and its id.
fn catches(client: &Client, shot: &InFlight) -> bool {
    let skill = HeldLauncher::of(&shot.item).and_then(|held| held.skill());
    let chance = catch_per_mille(client.skill_now(skill), client.bonused.attributes.agility);
    let (a, b) = shot.item.id.0.as_u64_pair();
    let seed = Seed::new(shot.launched).derive("boomerang catch");
    let roll = Seed::new(seed.at(&[a as i64, b as i64]))
        .rng()
        .range_u64(0, 1000);
    roll < chance
}

/// `item` back with `client`: into their hands if it can go there, else their
/// pack. Given back if there is no room.
fn receive(client: &mut Client, world: &ServerWorld, item: Item) -> Option<Item> {
    let item = match client.inventory.wear_new(item.clone()) {
        Ok(_) => None,
        Err(_) => client.inventory.give(item, world.stacks, &mut new_id).err(),
    };
    if item.is_none() {
        client.unsaved = true;
        client.update_speed(world.action_clock.ticks());
        client.send_inventory();
    }
    item
}
