//! What someone busy at something sounds like (sound effects plan PR 4):
//! picking, butchering, eating, drinking, setting something down,
//! relighting a gate or a companion at work (`ServerMessage::Busy`), each a short loop where they
//! stand for as long as the server says it takes; something else begun by
//! the same one ends it. A quick pick-up off the ground is one sound (the
//! player's own is `items`', from what they asked).

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{Busy, ServerMessage};

use super::loops::SoundLoop;
use super::news::{Standing, place_of};
use crate::common::SoundCue;
use crate::connection::FromServer;

/// A busy loop playing: whose (`None` the player's) and until when
/// (`Time`'s elapsed seconds).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct BusyLoop {
    who: Option<Id>,
    until: f32,
}

/// The key being busy at `busy` plays by, and whether it loops.
pub(super) fn busy_key(busy: Busy) -> (&'static str, bool) {
    match busy {
        Busy::Pick => ("busy.pick", true),
        Busy::Butcher => ("busy.butcher", true),
        Busy::Eat => ("busy.eat", true),
        Busy::Drink => ("busy.drink", true),
        Busy::SetDown => ("busy.set_down", true),
        Busy::Work(_) => ("busy.work", true),
        Busy::Relight => ("busy.relight", true),
        Busy::PickUp => ("item.pick_up", false),
    }
}

/// Starts a loop (or a sound) for each `Busy` the server tells of.
pub(super) fn take_busy(
    mut commands: Commands,
    time: Res<Time>,
    mut from_server: MessageReader<FromServer>,
    standing: Standing,
    playing: Query<(Entity, &BusyLoop)>,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        let &ServerMessage::Busy(who, busy, ticks) = message else {
            continue;
        };
        let (key, looped) = busy_key(busy);
        // The player's own pick-up is played as they ask for it.
        if !looped && who.is_none() {
            continue;
        }
        let Some(at) = place_of(who, &standing) else {
            continue;
        };
        for (entity, old) in &playing {
            if old.who == who {
                commands.entity(entity).despawn();
            }
        }
        if ticks == 0 {
            continue; // stopped
        }
        if !looped {
            cues.write(SoundCue::at(key, at));
            continue;
        }
        let seconds = (f64::from(ticks) / ACTION_TICKS_PER_SECOND) as f32;
        let until = time.elapsed_secs() + seconds;
        let key = key.to_owned();
        let held = SoundLoop {
            key,
            at: Some(at),
            gain: 1.0,
        };
        commands.spawn((held, BusyLoop { who, until }));
    }
}

/// Ends busy loops whose time is up.
pub(super) fn end_busy(
    mut commands: Commands,
    time: Res<Time>,
    playing: Query<(Entity, &BusyLoop)>,
) {
    let now = time.elapsed_secs();
    for (entity, held) in &playing {
        if now >= held.until {
            commands.entity(entity).despawn();
        }
    }
}
