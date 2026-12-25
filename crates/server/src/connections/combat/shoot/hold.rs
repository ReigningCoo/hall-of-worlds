//! Catching mobs (ranged weapons plan PR 7): bolas trip a mob round the legs
//! and slow it (`ranged::bolas`), then fall at its feet; a net or a lasso
//! stays on it, holding it still (`entities::entangle_mob`) for as long as
//! struggling free takes (`ranged::hold_ms`), those watching told it holds it
//! (`ShotNews::Holds`). A lasso holds a second at a time, only while its
//! thrower is on the level within its line's reach. Once free (or the mob
//! gone) it is pulled back on its line if it can be (`back.rs`), else it
//! lies where the mob stood.

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::ShotNews;
use shared::ranged::{
    Entangler, HeldLauncher, LASSO_STEP_MS, Tangle, bolas, hold, hold_ms, line_units, ms_ticks,
};
use shared::spot::Spot;
use shared::world::WorldId;

use super::InFlight;
use super::back::{pull_in, thrower_at};
use super::fly::{Present, present};
use super::seen::tell_watching;
use super::stop::drop_left;
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::{MobHit, entangle_mob, free_mob, held_mob};

/// A net or lasso holding a mob.
#[derive(Clone, Debug)]
pub(super) struct Hold {
    /// The throw, as it was when it caught the mob.
    pub shot: InFlight,
    pub on: Id,
    pub tangle: Tangle,
    /// Where the mob was last.
    at: Spot,
    /// The action tick it is free on, and (a lasso) when to hold it again.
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
    let (tangle, first) = match entangler {
        Entangler::Lasso => (Tangle::Lassoed, ms.min(LASSO_STEP_MS)),
        _ => (Tangle::Netted, ms),
    };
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

/// Keeps up client `i`'s holds on world `on`: a lasso held again while
/// pulled; any let go once free, its mob gone or (a lasso) its thrower away.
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
        if tick >= held.until || held.tangle == Tangle::Lassoed && !pulled(&clients[i], world, held)
        {
            free_mob(world, place, held.on, held.tangle, tick);
            let_go(clients, i, world, held);
            return false;
        }
        if held.tangle == Tangle::Lassoed && tick >= held.next_step {
            let left_ms = (held.until - tick) * 1000 / ACTION_TICKS_PER_SECOND as u64;
            let ms = LASSO_STEP_MS.min(left_ms);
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
