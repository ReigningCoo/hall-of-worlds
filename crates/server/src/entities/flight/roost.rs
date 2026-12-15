//! Roosting (Bestiary plan PR 18, `shared::behaviour::Active`): bats and owls
//! are out by night and roost by day, and any `Day` kind the other way round.
//! Day is any sun in the sky (`ServerWorld::daytime`). A roosting flyer keeps
//! still and lands (`flight.rs`, this module's parent), notices only someone within
//! `ROUSED_WITHIN` (`choice::choose`), and goes for nothing lying about.
//! One already fighting carries on until its fight is over.

use super::super::Mob;
use crate::ServerWorld;

impl Mob {
    /// Whether it is roosting now: as last worked out by `roost_all`.
    pub(crate) fn roosting(&self) -> bool {
        self.wings.is_some_and(|wings| wings.roosting)
    }
}

/// Every flyer's roosting this tick, by the time of day.
pub(in super::super) fn roost_all(world: &mut ServerWorld) {
    let day = world.daytime();
    let (populations, behaviours) = (&mut world.populations.0, &world.populations.1);
    for population in populations.values_mut() {
        for mob in &mut population.mobs {
            let asleep = behaviours.of(mob.kind).active.asleep(day) && mob.target.is_none();
            if let Some(wings) = mob.wings.as_mut() {
                wings.roosting = asleep;
            }
        }
    }
}

#[cfg(test)]
mod tests;
