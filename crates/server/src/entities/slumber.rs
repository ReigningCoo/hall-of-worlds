//! Sleeping on a hoard (dragons plan PR 4): a kind that hoards
//! (`shared::mob::hoards`) sleeps whenever it is at home, at rest and has
//! noticed nobody for a while, day or night. Asleep it sees nobody and hears
//! less well (`dulled`); any noise it does hear wakes it, roaring, and so does
//! harm. It wakes caught off guard (`alert.rs`), so whoever woke it has its
//! reaction's moment first. Players see it asleep (`EntityLook::asleep`).

use shared::noise::Noise;

use super::curious::call_out;
use super::{Doing, Mob};
use crate::ServerWorld;

/// How long it is undisturbed at home before it sleeps, in ticks: 30 seconds.
const SLEEPS_AFTER: u64 = 600;
/// What sleep leaves of how far it hears a noise, per mille.
const DULLED_PER_MILLE: u32 = 500;

/// The sleep of a mob that sleeps on a hoard. Not saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Slumber {
    asleep: bool,
    /// The tick it was last disturbed or away from its bed.
    stirred: u64,
}

impl Slumber {
    /// The sleep of a new mob, if it is one that sleeps: awake to begin with.
    pub(super) fn of(spawn: &shared::mob::Spawn) -> Option<Self> {
        spawn.has_hoard().then(Self::default)
    }
}

impl Mob {
    /// Whether it is asleep on its hoard.
    pub(crate) fn asleep(&self) -> bool {
        self.slumber.is_some_and(|slumber| slumber.asleep)
    }

    /// Puts one that sleeps to sleep: how its level finds it.
    pub(super) fn put_to_sleep(&mut self) {
        if let Some(slumber) = &mut self.slumber {
            slumber.asleep = self.doing == Doing::Idle;
        }
    }

    /// `noise` as it hears it: less of it, asleep.
    pub(super) fn dulled(&self, noise: Noise) -> Noise {
        match self.asleep() {
            true => Noise {
                loudness: noise.loudness * DULLED_PER_MILLE / 1000,
                ..noise
            },
            false => noise,
        }
    }

    /// Whether nothing keeps it from sleeping.
    fn undisturbed(&self) -> bool {
        self.doing == Doing::Idle
            && self.target.is_none()
            && self.position == self.home
            && self.way_back.is_empty()
            && self.wariness.is_unaware()
            && self.companion().is_none()
    }
}

/// Every sleeper's sleep this tick: those disturbed wake with a roar, those
/// long undisturbed fall asleep.
pub(super) fn slumber_all(world: &mut ServerWorld, tick: u64) {
    let behaviours = world.populations.1.clone();
    for population in world.populations.0.values_mut() {
        let noises = &mut population.noises;
        for mob in &mut population.mobs {
            let undisturbed = mob.undisturbed();
            let Some(slumber) = &mut mob.slumber else {
                continue;
            };
            if undisturbed {
                slumber.asleep |= tick.saturating_sub(slumber.stirred) >= SLEEPS_AFTER;
                continue;
            }
            slumber.stirred = tick;
            if std::mem::take(&mut slumber.asleep) {
                mob.think.wake(super::think::Wake::Alarm);
                call_out(noises, mob, &behaviours);
            }
        }
    }
}

#[cfg(test)]
mod tests;
