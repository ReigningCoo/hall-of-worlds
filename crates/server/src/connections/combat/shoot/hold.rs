//! Catching mobs (ranged weapons plan PR 7): bolas trip a mob round the legs
//! and slow it (`ranged::bolas`), then fall at its feet; a net or a lasso
//! stays on it, holding it still (`entities::entangle_mob`) for as long as
//! struggling free takes (`ranged::hold_ms`), those watching told it holds it
//! (`ShotNews::Holds`). Each holds a second at a time, so whoever is let go
//! early is soon free: a lasso only while its thrower is on the level within
//! its line's reach, either only while its thrower is connected. Once free
//! (or the mob gone) it is pulled back on its line if it can be (`back.rs`),
//! else it lies where the mob stood.

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::ShotNews;
use shared::ranged::{
    Entangler, HeldLauncher, TANGLE_STEP_MS, Tangle, bolas, hold, hold_ms, line_units, ms_ticks,
};
use shared::spot::Spot;
use shared::world::WorldId;

use super::InFlight;
use super::back::{pull_in, thrower_at};
use super::fly::{Present, present};
use super::seen::tell_watching;
use super::stop::drop_left;
use crate::connections::Client;
use crate::entities::{MobHit, entangle_mob, free_mob, held_mob};
use crate::{ServerWorld, ServerWorlds};

/// A net or lasso holding a mob.
#[derive(Clone, Debug)]
pub(super) struct Hold {
    /// The throw, as it was when it caught the mob.
    pub shot: InFlight,
    pub on: Id,
    pub tangle: Tangle,
    /// Where the mob was last.
    at: Spot,
    /// The action tick it is free on, and when to hold it again until then.
    until: u64,
    next_step: u64,
}

/// `shot` hit mob `mob` (`hit`, still alive): bolas trip or slow it; a net
/// or lasso catches it, whether it does (and so stops flying).
pub(super) fn entangle(
    clients: &mut [Client],
    (i, world): (usize, &mut ServerWorld),
    (shot, present): (&InFlight, &Present),
    (mob, hit): (Id, &MobHit),
) -> bool {
    let Some(entangler) = Entangler::of(&shot.item) else {
        return false;
    };
    let tick = world.action_clock.ticks();
    let Some((at, strength, size)) = held_mob(world, shot.place, mob) else {
        return false;
    };
    if entangler == Entangler::Bolas {
        let location = hit.struck.map(|struck| struck.part.location());
        entangle_mob(world, shot.place, mob, bolas(location, size, tick), tick);
        return false;
    }
    let skill = HeldLauncher::of(&shot.item).and_then(|held| held.skill());
    let quality = shot.item.quality.unwrap_or_default();
    let ms = hold_ms(
        entangler,
        quality,
        clients[i].skill_now(skill),
        strength,
        false,
    );
    let tangle = match entangler {
        Entangler::Lasso => Tangle::Lassoed,
        _ => Tangle::Netted,
    };
    let first = ms.min(TANGLE_STEP_MS);
    entangle_mob(
        world,
        shot.place,
        mob,
        vec![hold(tangle, tick, first)],
        tick,
    );
    clients[i].shooting.holds.push(Hold {
        shot: shot.clone(),
        on: mob,
        tangle,
        at,
        until: tick + ms_ticks(ms),
        next_step: tick + ms_ticks(first),
    });
    let news = ShotNews::Holds {
        id: shot.id,
        on: mob,
    };
    tell_watching(clients, present, shot, news);
    true
}

/// Nets and lassos of the clients who have gone let go of whoever they hold,
/// and lie where they stood, saved at once: called before those clients are
/// forgotten, their holds with them.
pub(in crate::connections) fn let_go_of_gone(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for i in 0..clients.len() {
        if !clients[i].gone {
            continue;
        }
        while let Some(hold) = clients[i].shooting.holds.first() {
            let on = hold.shot.world;
            let world = worlds.of(on);
            keep_holds(clients, i, world, on);
            world.save_sites();
        }
    }
}

/// Keeps up client `i`'s holds on world `on`: held again a second at a time;
/// any let go once free, its mob or its thrower gone, or (a lasso) its
/// thrower away.
pub(in crate::connections) fn keep_holds(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    on: Option<WorldId>,
) {
    let tick = world.action_clock.ticks();
    let mut holds = std::mem::take(&mut clients[i].shooting.holds);
    holds.retain_mut(|held| {
        if held.shot.world != on {
            return true;
        }
        let place = held.shot.place;
        let Some((at, _, _)) = held_mob(world, place, held.on) else {
            let_go(clients, i, world, held);
            return false;
        };
        held.at = at;
        let thrower = &clients[i];
        let loose = thrower.gone || held.tangle == Tangle::Lassoed && !pulled(thrower, world, held);
        if tick >= held.until || loose {
            free_mob(world, place, held.on, held.tangle, tick);
            let_go(clients, i, world, held);
            return false;
        }
        if tick >= held.next_step {
            let left_ms = (held.until - tick) * 1000 / ACTION_TICKS_PER_SECOND as u64;
            let ms = TANGLE_STEP_MS.min(left_ms);
            entangle_mob(
                world,
                place,
                held.on,
                vec![hold(held.tangle, tick, ms)],
                tick,
            );
            held.next_step = tick + ms_ticks(ms);
        }
        true
    });
    holds.append(&mut clients[i].shooting.holds);
    clients[i].shooting.holds = holds;
}

/// Whether the lasso's thrower still pulls: on its level, within its reach.
fn pulled(thrower: &Client, world: &ServerWorld, hold: &Hold) -> bool {
    let reach = line_units(&hold.shot.item).unwrap_or(0);
    thrower_at(thrower, world, &hold.shot).is_some_and(|at| at.distance(hold.at) <= reach)
}

/// `hold` lets go where its mob was: pulled back on its line if it can be,
/// else left lying there.
fn let_go(clients: &mut [Client], i: usize, world: &mut ServerWorld, hold: &mut Hold) {
    let mut shot = hold.shot.clone();
    if pull_in(&clients[i], world, &mut shot, hold.at) {
        clients[i].shooting.flying.push(shot);
        return;
    }
    let present = present(clients, world, shot.world, shot.place);
    drop_left(world, &shot, hold.at, shot.item.clone());
    let news = ShotNews::Landed {
        id: shot.id,
        at: hold.at,
        on: Some(hold.on),
        left: true,
    };
    tell_watching(clients, &present, &shot, news);
}
