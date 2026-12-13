//! Players' steps on a level each tick: scent left on the cells they step
//! off, and the sound of stepping into another, or, searching, of a tap a
//! second standing still (hidden pois plan PR 3), for its mobs to hear.

use std::collections::BTreeMap;

use shared::id::Id;

use super::noise::Made;
use super::{Scents, Someone, Spot};

/// How often old scent marks are thrown away, in ticks: every 10 seconds.
const SWEEP_EVERY: u64 = 200;

/// How often someone searching makes a sound standing still, in ticks: a tap
/// a second, as loud as their steps.
const TAP_EVERY: u64 = shared::energy::ACTION_TICKS_PER_SECOND as u64;

/// The steps heard this tick from those seen here (`spots`, of `here`),
/// leaving their scent and remembering where each stands (`last_at`).
pub(super) fn players_steps(
    (spots, here): (&[Spot], &[&Someone]),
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
                let feet = someone.footsteps;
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
