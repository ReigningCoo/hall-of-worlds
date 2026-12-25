//! Keeping the player's energy as the server does: what they spend, the work
//! they begin and call off, being let go of early, and starting again with
//! each welcome.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::ServerMessage;

use super::{PlayerEnergy, action_tick};
use crate::common::{PlayerSpeed, SpentEnergy, TimeFree, WorkEnergy};
use crate::connection::FromServer;

/// Every frame, playing or not, before anything is moved: work first, then
/// what was spent on anything else, so nothing said in the frame that ends
/// everything owed is lost.
pub(super) fn keep_energy(
    mut from_server: MessageReader<FromServer>,
    mut work: MessageReader<WorkEnergy>,
    mut spent: MessageReader<SpentEnergy>,
    (time, speed): (Res<Time>, Res<PlayerSpeed>),
    mut energy: ResMut<PlayerEnergy>,
    mut free: ResMut<TimeFree>,
) {
    let tick = action_tick(&time);
    let speed = speed.0;
    let per_second = f64::from(speed.max(1)) * ACTION_TICKS_PER_SECOND;
    let welcomed =
        |FromServer(message): &FromServer| matches!(message, ServerMessage::Welcome { .. });
    if from_server.read().filter(|it| welcomed(it)).count() > 0 {
        // Another character, or the same one back: the server starts them
        // with nothing owed, but for what still holds them (`character`).
        *energy = PlayerEnergy::default();
    }
    // The time up to now went at the old speed.
    let old_speed = energy.speed.max(1);
    if old_speed != speed {
        energy.energy.settle(tick, old_speed);
        energy.speed = speed;
    }
    // Owed after any work, as what is spent is.
    let mut paralysed = 0;
    for work in work.read() {
        match *work {
            WorkEnergy::Begun(cost) => {
                energy.energy.work(tick, speed, cost);
                energy.stopped_for += f64::from(cost) / per_second;
            }
            WorkEnergy::CalledOff { penalty } => energy.energy.call_off(tick, speed, penalty),
            WorkEnergy::Paralysed { ticks } => paralysed += ticks,
            WorkEnergy::LetGo { before, sooner } => {
                energy.energy.let_go(tick, speed, (before, sooner));
            }
            WorkEnergy::Forgiven => {
                energy.energy.forgive(tick, speed);
                energy.waiting.clear();
            }
        }
        // A journey stops no longer than time is still owed.
        let owed = -energy.energy.at(tick, speed).min(0);
        energy.stopped_for = energy.stopped_for.min(owed as f64 / per_second);
    }
    if paralysed > 0 {
        energy.energy.paralyse(tick, speed, paralysed);
        energy.stopped_for += paralysed as f64 / ACTION_TICKS_PER_SECOND;
    }
    for &SpentEnergy(cost) in spent.read() {
        energy.energy.spend(tick, speed, cost);
        energy.stopped_for += f64::from(cost) / per_second;
    }
    let now = time.elapsed_secs_f64();
    let ready = energy.energy.ready_at(tick, speed);
    free.0 = match ready > tick {
        true => now + (ready - tick) as f64 / ACTION_TICKS_PER_SECOND,
        false => free.0.min(now),
    };
}

#[cfg(test)]
mod tests;
