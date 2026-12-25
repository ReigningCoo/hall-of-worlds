//! Players' steps on a level each tick: scent left on the cells they step
//! off, and the sound of stepping into another, or, searching, of a tap a
//! second standing still (hidden pois plan PR 3), for its mobs to hear; and
//! companions' (owner, 2026-12-17), the only mobs heard stepping.

use std::collections::BTreeMap;

use shared::id::Id;

use super::noise::Made;
use super::{Mob, Scents, Someone, Spot};

/// How often old scent marks are thrown away, in ticks: every 10 seconds.
const SWEEP_EVERY: u64 = 200;

/// How often someone searching makes a sound standing still, in ticks: a tap
/// a second, as loud as their steps.
const TAP_EVERY: u64 = shared::energy::ACTION_TICKS_PER_SECOND as u64;

/// The steps heard this tick from those seen here (`spots`, of `here`), on
/// `level` (lying snow quietens them), leaving their scent and remembering
/// where each stands (`last_at`).
pub(super) fn players_steps(
    (spots, here, level): (&[Spot], &[&Someone], &shared::dungeon::Level),
    last_at: &mut BTreeMap<Id, ((i64, i64), u32)>,
    scents: &mut Scents,
    tick: u64,
) -> Vec<Made> {
    let mut steps = Vec::new();
    for spot in spots {
        if let Some((was_at, _)) = last_at.insert(spot.id, (spot.position, spot.scent)) {
            scents.walked(spot.id, was_at, spot.position, spot.scent, tick);
            let someone = here.iter().find(|someone| someone.id == spot.id);
            let tapping = tick.is_multiple_of(TAP_EVERY);
            if let Some(someone) = someone
                && (was_at != spot.position || (tapping && someone.footsteps.searching))
            {
                let (x, y) = spot.position;
                let feet = someone.footsteps.in_snow(level.snow_at(x, y));
                steps.push(Made {
                    noise: shared::noise::Noise::footsteps(spot.at, feet),
                    by: Some(spot.id),
                    sneaker: feet.sneaking.then_some(spot.id),
                });
            }
        }
    }
    last_at.retain(|id, _| spots.iter().any(|spot| spot.id == *id));
    if tick.is_multiple_of(SWEEP_EVERY) {
        scents.sweep(tick);
    }
    steps
}

/// A companion's move from `was` (its cell and spot) costing `cost`: sneaking
/// with its owner it goes no quicker than a sneaking pace (as
/// `Client::sneak_cost`). Stepping into another cell it is heard next tick
/// (`noises`), as loud as a player by the armour it wears, half as loud
/// sneaking (no Sneaking skill: Claude's choice). The cost to spend; other
/// mobs' unchanged and silent.
pub(super) fn companion_moved(
    (mob, level): (&Mob, &shared::dungeon::Level),
    (was_at, was_spot): ((i64, i64), shared::spot::Spot),
    cost: u32,
    noises: &mut Vec<Made>,
) -> u32 {
    let Some(tie) = mob.companion() else {
        return cost;
    };
    if was_at != mob.position {
        let (x, y) = mob.position;
        noises.push(companion_step(mob, tie.sneaking, level.snow_at(x, y)));
    }
    match tie.sneaking && was_spot != mob.spot {
        true => {
            shared::energy::sneak_move_energy(cost, was_spot.fine_distance(mob.spot), mob.speed)
        }
        false => cost,
    }
}

/// A companion's step where it stands, sneaking or not, on lying snow or not.
pub(super) fn companion_step(mob: &Mob, sneaking: bool, on_snow: bool) -> Made {
    let feet = shared::noise::Footsteps {
        sneaking,
        searching: false,
        skill: 0,
        armour_grams: shared::bonus::armour_grams(&mob.worn),
        on_snow,
    };
    Made {
        noise: shared::noise::Noise::footsteps(mob.spot, feet),
        by: Some(mob.id),
        sneaker: None,
    }
}
