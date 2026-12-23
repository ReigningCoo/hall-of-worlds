//! What Health others were last seen with: as they came into sight
//! (`EntityLook::health`), then what harms and heals them, refilled here as
//! Health refills (`shared::vitals`), as nobody tells it again.

use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::{CALM_AFTER, REFILL_TICKS};

use crate::connection::FromServer;

/// Someone's Health when last told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Told {
    /// Per mille.
    left: u16,
    /// When it starts refilling, in the app's seconds.
    refills_from: f64,
}

impl Told {
    pub fn new(left: u16, calm_in: u64, now: f64) -> Self {
        Self {
            left,
            refills_from: now + seconds(calm_in),
        }
    }

    /// How much of their Health they have at `now`, from 0 to 1.
    pub fn share(self, now: f64) -> f32 {
        let refilling = (now - self.refills_from).max(0.0);
        let share = f64::from(self.left) / 1000.0 + refilling / seconds(REFILL_TICKS);
        share.min(1.0) as f32
    }
}

fn seconds(ticks: u64) -> f64 {
    ticks as f64 / ACTION_TICKS_PER_SECOND
}

/// Everyone in sight's Health, as last told.
#[derive(Resource, Default)]
pub(in crate::entities) struct SeenHealth(BTreeMap<Id, Told>);

impl SeenHealth {
    /// How much of their Health someone has, from 0 to 1: all of it until told.
    pub(super) fn share(&self, id: Id, now: f64) -> f32 {
        self.0.get(&id).map_or(1.0, |told| told.share(now))
    }
}

pub(in crate::entities) fn take_health(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    mut seen: ResMut<SeenHealth>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::EntitySeen(look) => {
                let told = Told::new(look.health.left, look.health.calm_in.into(), now);
                seen.0.insert(look.id, told);
            }
            // Healing doesn't put off refilling, but a wait may be under way.
            ServerMessage::AbilityLanded {
                target: Some(id),
                landed: Landed::Healed { left, .. },
                ..
            } => {
                let was = seen.0.get(id).map_or(now, |told| told.refills_from);
                let healed = Told {
                    left: *left,
                    refills_from: was.max(now),
                };
                seen.0.insert(*id, healed);
            }
            ServerMessage::AbilityLanded {
                target: Some(id),
                landed: Landed::Hit { left, .. },
                ..
            }
            | ServerMessage::Harmed { id, left, .. } => {
                seen.0.insert(*id, Told::new(*left, CALM_AFTER, now));
            }
            ServerMessage::EntityGone { id, .. } => {
                seen.0.remove(id);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
