//! Being held still (`bonus::Effect::holds_still`): collapsing drunk,
//! paralysed, gazed at by a floating eye, or caught by a net, a trap or
//! coils. The server has the player owe the time it lasts, so they can't act
//! until it is over; this owes the same here, so nothing is tried meanwhile.
//! A paralysis dispelled or cut short gives back what was left, as there.

use bevy::prelude::*;
use shared::bonus::Source;
use shared::energy::ticks_cost;
use shared::protocol::ServerMessage;
use shared::spell::PARALYSED;

use super::CharacterSheet;
use crate::common::{PlayerSpeed, SpentEnergy, WorkEnergy};
use crate::connection::FromServer;

/// When the sheet first shows an effect holding the player still, or holding
/// them longer (`seen`: until when each does), spends their speed for every
/// tick still to go, by the server's tick, which follows each sheet it sends;
/// when a spell's paralysis is to end sooner than it was, gives those back.
/// A welcome starts again: the server too has them owe only what is left.
pub(super) fn spend_holds(
    mut from_server: MessageReader<FromServer>,
    (sheet, speed): (Res<CharacterSheet>, Res<PlayerSpeed>),
    mut seen: Local<Vec<(Source, u64)>>,
    mut spent: MessageWriter<SpentEnergy>,
    mut work: MessageWriter<WorkEnergy>,
) {
    let mut told = None;
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Welcome { .. } => {
                seen.clear();
                told = None;
            }
            &ServerMessage::Clock { tick } => told = Some(tick),
            _ => {}
        }
    }
    let Some(now) = told else {
        return;
    };
    let held = |now| {
        let effects = sheet.0.effects.0.iter();
        effects.filter_map(move |effect| {
            let ticks = effect.held_for(now);
            (ticks > 0).then_some((effect.source, now + ticks))
        })
    };
    for (source, until) in held(now) {
        let before = seen.iter().find(|(of, _)| *of == source);
        let from = before.map_or(now, |(_, until)| now.max(*until));
        let cost = ticks_cost(until.saturating_sub(from), speed.0);
        if cost > 0 {
            spent.write(SpentEnergy(cost));
        }
    }
    let paralysis = Source::Spell(PARALYSED);
    if let Some(&(_, until)) = seen.iter().find(|(of, _)| *of == paralysis) {
        let ends = held(now).find(|(of, _)| *of == paralysis);
        let ends = ends.map_or(now, |(_, until)| until);
        let ticks = until.saturating_sub(ends);
        if ticks > 0 {
            work.write(WorkEnergy::LetGo { ticks });
        }
    }
    *seen = held(now).collect();
}

#[cfg(test)]
#[path = "collapse_tests.rs"]
mod tests;
