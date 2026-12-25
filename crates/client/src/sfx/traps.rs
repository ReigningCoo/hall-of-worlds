//! Traps' sounds as the player sees them (sound effects plan PR 5): a trap
//! going off (`trap.spring.pit`: one the player knows that shows once sprung,
//! turning seen), its burst of fire, spores or dust (`trap.burst.fire`),
//! disarming done, failed or setting it off, and a trap set. An alarm's bell
//! out of sight is the server's `heard.trap`. Noises by the hearing rule.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::id::Id;
use shared::noise::Source;
use shared::protocol::{Landed, ServerMessage, SpellNews};
use shared::spot::Spot;
use shared::trap::{Burst, Device, Disarmed, KnownTrap, TrapPiece};

use crate::common::SoundCue;
use crate::connection::FromServer;

use super::combat::{Fighters, fighter, noise_cue};

/// The traps the player knew on the level last told, by id: whether each
/// was seen. `None` until the first word on a level, which sounds nothing.
#[derive(Resource, Default)]
pub(super) struct SeenTraps(Option<HashMap<Id, bool>>);

/// A trap's sound, worked out from a message and what was known before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TrapSound {
    At(Spot, String),
    /// Where the player stands.
    Here(String),
}

/// The traps that went off between two words of what the player knows: one
/// that shows once sprung, unseen before (or not known) and seen now.
pub(super) fn sprung(before: &HashMap<Id, bool>, now: &[KnownTrap]) -> Vec<TrapSound> {
    (now.iter())
        .filter(|trap| trap.seen && before.get(&trap.id) != Some(&true))
        .filter_map(|trap| {
            let Some(TrapPiece::Device(device)) = trap.piece else {
                return None;
            };
            let shows = device.seen_once_sprung() && device != Device::Caltrops;
            shows.then(|| {
                let (x, y) = trap.at.cell();
                let at = Spot::middle_of((i64::from(x), i64::from(y)));
                TrapSound::At(at, format!("trap.spring.{}", device_key(device)))
            })
        })
        .collect()
}

/// What a burst or the player's own disarming or setting sounds like.
pub(super) fn trap_sounds(message: &ServerMessage) -> Vec<TrapSound> {
    let here = |key: &str| vec![TrapSound::Here(key.to_owned())];
    match message {
        ServerMessage::Spell(SpellNews::TrapBurst(burst)) => {
            if burst.seconds < burst.burst.seconds() {
                // Come upon after it went off: seen, not heard again.
                return Vec::new();
            }
            let Some(&(x, y)) = burst.cells.get(burst.cells.len() / 2) else {
                return Vec::new();
            };
            let key = match burst.burst {
                Burst::Fire => "trap.burst.fire",
                Burst::Spores => "trap.burst.spores",
                Burst::Dust => "trap.burst.dust",
            };
            vec![TrapSound::At(Spot::middle_of((x, y)), key.to_owned())]
        }
        ServerMessage::AbilityLanded {
            who: None, landed, ..
        } => match landed {
            Landed::Disarmed(Disarmed::Done) => here("trap.disarm.done"),
            Landed::Disarmed(Disarmed::Failed) => here("trap.disarm.failed"),
            Landed::Disarmed(Disarmed::SetOff) => here("trap.spring"),
            Landed::TrapSet(Ok(_)) => here("trap.set"),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// A device's part of a key.
pub(super) const fn device_key(device: Device) -> &'static str {
    match device {
        Device::Snare => "snare",
        Device::JawTrap => "jaws",
        Device::Pit { .. } => "pit",
        Device::Spikes => "spikes",
        Device::Caltrops => "caltrops",
        Device::ArrowTrap => "arrow",
        Device::Flaming(_) => "flaming",
        Device::Net => "net",
        Device::Deadfall => "deadfall",
        Device::Trapdoor => "trapdoor",
        Device::Gas => "gas",
        Device::Alarm => "alarm",
        Device::Needle => "needle",
    }
}

/// Plays each trap's sounds.
pub(super) fn take_traps(
    mut from_server: MessageReader<FromServer>,
    mut seen: ResMut<SeenTraps>,
    fighters: Fighters,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        let mut sounds = trap_sounds(message);
        match message {
            ServerMessage::Traps(now, _) => {
                if let Some(before) = &seen.0 {
                    sounds.extend(sprung(before, now));
                }
                seen.0 = Some(now.iter().map(|trap| (trap.id, trap.seen)).collect());
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => seen.0 = None,
            _ => {}
        }
        for sound in sounds {
            let (at, key) = match sound {
                TrapSound::At(at, key) => (at, key),
                TrapSound::Here(key) => match fighter(None, &fighters) {
                    Some((at, _)) => (at, key),
                    None => continue,
                },
            };
            cues.write(noise_cue(key, Source::Trap, at));
        }
    }
}
