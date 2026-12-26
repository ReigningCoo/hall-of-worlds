//! A player shooting or throwing (ranged weapons plan PR 5): Ranged Attack
//! with the ranged weapon or throwing blade held (`Inventory::held_launcher`),
//! at a mob in sight or the way they face, never in The Way Inn. It winds up
//! by `ranged::shot_timing` (drawing and aiming), costing the reload too;
//! then the ammunition (from a belt holder first, `ammo_to_use`) or the
//! thing thrown leaves the inventory, turned off its aim by the spread
//! (`ranged::deviate`), and flies a stretch every tick (`shoot/fly.rs`) as a
//! spell's missiles do, until it meets someone, a wall or the floor
//! (`shoot/stop.rs`). Every player who sees some of its way is told
//! (`ShotNews`, `shoot/seen.rs`).
//! PR 7: a boomerang meeting nobody comes back to be caught, and nets,
//! lassos and harpoons are pulled back on their lines (`shoot/back.rs`);
//! bolas trip or slow a mob, and nets and lassos hold it (`shoot/hold.rs`).
//! PR 9: mobs' shots fly the same way, kept with their world, harming
//! players they meet (`shoot/mob.rs`, `shoot/on_player.rs`). Traps plan PR 8:
//! arrow traps' shots fly with them (`shoot/trap.rs`).

mod back;
mod fly;
mod follow;
mod hold;
mod loose;
mod mob;
mod on_player;
mod seen;
mod stop;
mod trap;

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::{Shot, skill_percent};
use shared::id::Id;
use shared::item::Item;
use shared::protocol::{ServerMessage, ShotId};
use shared::ranged::{Flight, HeldLauncher, ShotTiming, ammo_to_use, shot_timing, tied_tools};
use shared::skill::SkillId;
use shared::world::WorldId;

use crate::ServerWorld;
use crate::combat::{Act, Pending, ticks_for};
use crate::connections::Client;
use crate::storage::SiteId;

#[cfg(test)]
pub(in crate::connections) use fly::fly_due;
pub(in crate::connections) use fly::fly_shots;
pub(in crate::connections) use hold::let_go_of_gone;
pub(super) use loose::land_shot;
pub(crate) use mob::{MobShots, fly_mob_shots, loose_mob_shots};
pub(crate) use trap::{TrapShot, loose_trap_shot};

/// A player's shots and throws still in flight, and nets and lassos holding
/// someone.
#[derive(Clone, Debug, Default)]
pub(crate) struct Shooting {
    flying: Vec<InFlight>,
    holds: Vec<hold::Hold>,
    /// Shots loosed so far, numbering the next (`ShotId`).
    shots: u32,
}

/// One shot or throw flying.
#[derive(Clone, Debug)]
struct InFlight {
    id: ShotId,
    flight: Flight,
    /// What flies: one arrow, the club thrown.
    item: Item,
    /// What it carries to whoever it meets.
    shot: Shot,
    /// The world, level (its population's) and own level (`Visit::index`) it
    /// flies on, and the site whose ground it falls on.
    world: Option<WorldId>,
    place: (SiteId, u32),
    here: u32,
    ground: SiteId,
    /// The action tick it left on, and units flown so far.
    launched: u64,
    along: u64,
    /// Whether those who see it have been told it is flying (once every
    /// client has had its turn, `fly_shots`).
    told: bool,
    /// The players told of it (`seen.rs`), who are told what becomes of it.
    watching: Vec<Id>,
    /// Out from its thrower, or coming back to them.
    way: Way,
}

/// Which way a flight goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// Out, meeting whoever is in its way.
    Out,
    /// Back to its thrower (a boomerang, a line pulled in), meeting nobody.
    Back,
}

impl Client {
    /// A skill's value now with every bonus, as a percentage.
    pub(super) fn skill_now(&self, skill: Option<SkillId>) -> u64 {
        let value = skill.map_or(0, |id| {
            (self.bonused.raised).value(id, self.sheet.skills.value(id))
        });
        skill_percent(value)
    }

    /// How long a shot with `held` takes for them now.
    fn shot_timing(&self, held: &HeldLauncher) -> ShotTiming {
        let from = (held.ranged()).and_then(|form| ammo_to_use(&self.inventory, form));
        let tools = tied_tools(&self.inventory);
        let strength = self.bonused.attributes.strength;
        let skill = self.skill_now(held.skill());
        shot_timing(held, strength, skill, from.map(|(_, from)| from), &tools)
    }
}

/// Begins Ranged Attack, at `target` if one is asked for and in sight (the
/// player already turned to it), else the way they face: whether the client
/// stays, and the cost (the whole shot, reloading too).
pub(super) fn start_shot(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Option<Id>,
) -> (bool, u32) {
    let refused = if crate::sites::in_inn(client) {
        Some("no shooting in The Way Inn")
    } else if client.visit.is_none() {
        Some("off levels")
    } else if target.is_some_and(|target| client.mob_in_sight(world, target).is_none()) {
        Some("the target isn't in sight")
    } else if !loose::can_loose(client) {
        Some("nothing to shoot or throw")
    } else {
        None
    };
    if let Some(why) = refused {
        debug!("Not shooting: {why}");
        return (true, 0);
    }
    let held = client.inventory.held_launcher();
    let Some((with, timing)) = held.map(|held| (held.item.id, client.shot_timing(&held))) else {
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let me = client.entity_id();
    let lands_in = ticks_for(timing.wind_up(), client.speed);
    client.fight.pending = Some(Pending {
        target: target.unwrap_or(me),
        act: Act::Shoot(with),
        lands_at: tick + lands_in,
    });
    if target.is_some() {
        let limits = client.limits(tick);
        client.sheet.vitals.in_combat(limits, tick);
        client.send_vitals(tick);
    }
    let cost = timing.cost();
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::RangedAttack,
        target,
        lands_in: lands_in as u32,
        ready_in: ticks_for(cost, client.speed) as u32,
    });
    (stayed, cost)
}

#[cfg(test)]
mod catch_tests;
#[cfg(test)]
pub(super) mod tests;
