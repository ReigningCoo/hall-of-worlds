//! How broken each gate near looks now (endgame), eased between what the
//! server tells: how burnt its stone is and how much of its water is there,
//! and the moment it is restored. What draws a gate reads it here (`stone`,
//! `visited`, `scorch`, `light`, the world map's gates).

use bevy::prelude::*;
use shared::dark_gate::{FULL_RECOVERY, GateState};
use shared::protocol::BrokenGate;
use std::collections::{BTreeMap, HashSet};

use super::ease::{Ease, since};
use super::stone::GateStoneOf;
use crate::common::{BrokenGates, OwnEndgame};

/// How long a gate takes to be restored before one's eyes, in seconds, and
/// for how much of that light climbs it, healing it, before fading
/// (`gate_stone.wesl`'s `CLIMB_SHARE`).
pub(super) const RESTORING_SECONDS: f32 = 6.0;
const CLIMB_SHARE: f32 = 0.6;
/// How long one takes to burn right through, going dark before one's eyes;
/// and the least any smaller change takes, longer than the server is between
/// telling them.
const BURNING_SECONDS: f32 = 8.0;
const LEAST_SECONDS: f32 = 1.5;
/// A gate seen for less than this, in seconds, has just come into sight: it is
/// drawn as it is, not changing to it.
const NEWLY_SEEN: f32 = 2.0;

/// How one gate looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BrokenLook {
    /// How burnt the stone is, 0 to 1.
    pub(super) burn: Ease,
    /// How much of its water is there, 0 to 1.
    pub(super) fill: Ease,
    /// When it began to be restored.
    pub(super) restored: Option<f32>,
}

/// How burnt a gate is and how much of its water is there. A dark one that
/// lets the player through (they have won) has all its water: only its stone
/// is broken (owner).
fn aim(gate: &BrokenGate, won: bool) -> (f32, f32) {
    match gate.state {
        GateState::Working => (0.0, 1.0),
        GateState::Dark => (1.0, if gate.open { 1.0 } else { 0.0 }),
        GateState::Recovering { share } => {
            let back = share as f32 / FULL_RECOVERY as f32;
            (1.0 - back, if won { 1.0 } else { back })
        }
    }
}

impl BrokenLook {
    fn still((burn, fill): (f32, f32)) -> Self {
        Self {
            burn: Ease::still(burn),
            fill: Ease::still(fill),
            restored: None,
        }
    }

    fn turn_to(&mut self, (burn, fill): (f32, f32), now: f32) {
        let go = |ease: Ease, to: f32| {
            let far = (ease.at(now) - to).abs();
            ease.towards(to, now, (far * BURNING_SECONDS).max(LEAST_SECONDS))
        };
        self.burn = go(self.burn, burn);
        self.fill = go(self.fill, fill);
        self.restored = None;
    }

    fn restore(&mut self, now: f32) {
        let healing = RESTORING_SECONDS * CLIMB_SHARE;
        self.burn = self.burn.towards(0.0, now, healing);
        self.fill = self.fill.towards(1.0, now, healing);
        self.restored = Some(now);
    }
}

/// Every gate near that isn't whole, or is just being restored, by its Hall
/// gate (`GatePlace::number`).
#[derive(Resource, Default)]
pub struct BrokenLooks(pub(super) BTreeMap<u32, BrokenLook>);

impl BrokenLooks {
    pub(super) fn get(&self, place: u32) -> Option<&BrokenLook> {
        self.0.get(&place)
    }

    /// How much of its light a gate gives now, 0 to 1: as much as its water.
    pub fn light(&self, place: u32, time: &Time) -> f32 {
        let now = time.elapsed_secs_wrapped();
        self.get(place).map_or(1.0, |look| look.fill.at(now))
    }

    /// Takes in what the server says now. `watched` are the gates the player
    /// has been looking at, which change before their eyes; any other is
    /// drawn as it is at once.
    fn follow(&mut self, broken: &BrokenGates, won: bool, watched: &HashSet<u32>, now: f32) {
        for (&place, gate) in &broken.0 {
            let aim = aim(gate, won);
            if !watched.contains(&place) {
                self.0.insert(place, BrokenLook::still(aim));
                continue;
            }
            self.0
                .entry(place)
                .or_insert(BrokenLook::still((0.0, 1.0)))
                .turn_to(aim, now);
        }
        self.0.retain(|place, look| {
            if broken.0.contains_key(place) || look.restored.is_some() {
                return true;
            }
            look.restore(now);
            watched.contains(place)
        });
    }

    /// Stills what has arrived, and forgets gates restored.
    fn settle(&mut self, now: f32) {
        self.0.retain(|_, look| {
            look.burn = look.burn.settled(now);
            look.fill = look.fill.settled(now);
            look.restored
                .is_none_or(|start| since(start, now) < RESTORING_SECONDS)
        });
    }
}

/// Every frame: keeps each broken gate's look.
pub(super) fn keep_looks(
    time: Res<Time>,
    broken: Res<BrokenGates>,
    own: Res<OwnEndgame>,
    mut looks: ResMut<BrokenLooks>,
    stones: Query<(&GateStoneOf, &InheritedVisibility)>,
    mut seen: Local<BTreeMap<u32, f32>>,
) {
    let now = time.elapsed_secs_wrapped();
    let in_sight: HashSet<u32> = stones
        .iter()
        .filter(|(_, shown)| shown.get())
        .map(|(stone, _)| stone.place)
        .collect();
    seen.retain(|place, _| in_sight.contains(place));
    for place in in_sight {
        *seen.entry(place).or_default() += time.delta_secs();
    }
    if broken.is_changed() || own.is_changed() {
        let watched = seen
            .iter()
            .filter(|&(_, &long)| long >= NEWLY_SEEN)
            .map(|(&place, _)| place)
            .collect();
        looks.follow(&broken, own.past, &watched, now);
    }
    looks.settle(now);
}

#[cfg(test)]
mod tests;
