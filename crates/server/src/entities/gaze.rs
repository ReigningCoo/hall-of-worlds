//! Floating eyes' gaze (Bestiary plan PR 16): each tick, an eye whose gaze is
//! due (`spell::gaze_due`) and that is after someone looks at them, if they
//! are in its field of view, within reach and with a clear line between them
//! (`spell::can_gaze`). Its Mind row against theirs (`spell::gaze_holds`):
//! a player held is the connection's to tell (`connections::gazed::gaze_on_player`);
//! a mob held spends the energy it lasts at once, as a spell's paralysis
//! does. Nothing here is saved.

use shared::bonus::Source;
use shared::id::Id;
use shared::spell::{can_gaze, gaze_due, gaze_holds, gaze_power, gaze_resistance, gazed};

use super::spells::find;
use crate::ServerWorld;
use crate::combat::luck;
use crate::connections::Client;
use crate::storage::SiteId;

/// One eye's gaze falling on whoever it is after.
#[derive(Clone, Copy, Debug)]
struct Gaze {
    place: (SiteId, u32),
    eye: Id,
    target: Id,
    power: u64,
}

/// Every eye whose gaze is due at `tick` looks at whoever it is after, and
/// holds them still if it can. Who was held: (the eye, them).
pub(crate) fn gaze_all(
    clients: &mut [Client],
    world: &mut ServerWorld,
    tick: u64,
) -> Vec<(Id, Id)> {
    let gazes = due(clients, world, tick);
    let mut held = Vec::new();
    for gaze in gazes {
        let on_player = clients.iter_mut().find(|c| c.entity_id() == gaze.target);
        let holds = match on_player {
            Some(client) => {
                crate::connections::gazed::gaze_on_player(client, (gaze.eye, gaze.power), tick)
            }
            None => gaze_on_mob(world, gaze, tick),
        };
        if holds {
            held.push((gaze.eye, gaze.target));
        }
    }
    held
}

/// The gazes that fall at `tick`: by eyes after someone it can see on its
/// level.
fn due(clients: &[Client], world: &ServerWorld, tick: u64) -> Vec<Gaze> {
    let mut gazes = Vec::new();
    for (&place, population) in &world.populations.0 {
        for eye in &population.mobs {
            let Some(target) = eye.target else {
                continue;
            };
            if !eye.kind.gazes() || eye.still || !gaze_due(eye.id, tick) {
                continue;
            }
            let player = clients.iter().find(|c| c.entity_id() == target);
            let at = match player {
                Some(client) => (client.visit.as_ref())
                    .filter(|visit| visit.population() == place)
                    .map(|visit| visit.spot()),
                None => (population.mobs.iter())
                    .find(|one| one.id == target)
                    .map(|one| one.spot),
            };
            let Some(at) = at else {
                continue;
            };
            if !can_gaze(&population.level, &eye.cone(), at) {
                continue;
            }
            let attributes = eye.spells.attributes().unwrap_or(&eye.attributes);
            gazes.push(Gaze {
                place,
                eye: eye.id,
                target,
                power: gaze_power(attributes),
            });
        }
    }
    gazes
}

/// `gaze` falls on a mob: whether it held it.
fn gaze_on_mob(world: &mut ServerWorld, gaze: Gaze, tick: u64) -> bool {
    let Some(one) = find(world, gaze.place, gaze.target) else {
        return false;
    };
    if one.spells.is_under(Source::Gazed) {
        return false;
    }
    let attributes = one.spells.attributes().unwrap_or(&one.attributes);
    let resistance = gaze_resistance(attributes, None) * one.spells.resisting() / 1000;
    let mut rng = luck(tick, gaze.eye, gaze.target);
    if !gaze_holds(gaze.power, resistance, &mut rng) {
        return false;
    }
    let effect = gazed(tick);
    let ticks = effect.end.unwrap_or(tick).saturating_sub(tick);
    let cost = u32::try_from(u64::from(one.speed) * ticks).unwrap_or(u32::MAX);
    one.energy.spend(tick, one.speed, cost);
    one.spells.lay(effect);
    one.refresh_spells(tick);
    true
}

#[cfg(test)]
mod tests;
