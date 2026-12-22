//! Playing the cues: each resolved through the banks, played on its channel
//! through Bevy's audio, panned and quietened by where it was made, within
//! limits so a big fight doesn't drown everything.

use bevy::audio::Volume;
use bevy::prelude::*;

use super::bank::{BankEntry, resolve};
use shared::sound::{Listener, best_share};

use super::hearing::{Ears, spot_of};
use super::library::Sounds;
use super::log::{CueOutcome, CueRecord, SoundLog};
use super::place::{distance_gain, heard_from};
use crate::common::{SmoothPosition, SoundCue, SoundHeard, ViewTurn};
use crate::player::Player;
use crate::sound::ChannelVolumes;

/// The most of one key playing at once.
const PER_KEY: usize = 4;
/// The most sound effects playing at once.
const IN_ALL: usize = 24;

/// A one-shot sound effect playing, by the key it was asked for.
#[derive(Component)]
pub(super) struct Voice(pub String);

/// The listener every sound effect is panned for.
pub(super) fn spawn_listener(mut commands: Commands) {
    commands.spawn((SpatialListener::new(0.6), Transform::default()));
}

/// Where the player stands and how the view is turned, for placing sounds.
#[derive(Clone, Copy)]
pub(super) struct Hearer {
    pub at: Vec2,
    pub turn: f32,
}

impl Hearer {
    /// The gain left after distance, and the direction to put it in; none
    /// for a sound made nowhere in particular.
    pub fn place(self, at: Option<Vec3>) -> (f32, Option<Vec3>) {
        match at {
            None => (1.0, None),
            Some(at) => {
                let offset = at.truncate() - self.at;
                let gain = distance_gain(offset.length());
                (gain, Some(heard_from(offset, self.turn)))
            }
        }
    }
}

pub(super) fn hearer(player: &Query<&SmoothPosition, With<Player>>, turn: &ViewTurn) -> Hearer {
    let at = player
        .single()
        .map(|p| Vec2::new(p.x as f32, p.y as f32))
        .unwrap_or_default();
    Hearer { at, turn: turn.0 }
}

/// A small random number generator for variants and pitch: nothing here is
/// game state, so it needn't agree with anything.
#[derive(Resource)]
pub(super) struct Dice(u64);

impl Default for Dice {
    fn default() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }
}

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A whole number below `below`.
    pub fn below(&mut self, below: usize) -> usize {
        (self.next() % below.max(1) as u64) as usize
    }

    /// A number from −1 to 1.
    pub fn spread(&mut self) -> f32 {
        (self.next() % 2001) as f32 / 1000.0 - 1.0
    }
}

/// Plays every cue sent this frame, and tells of each marked one heard
/// (`SoundHeard`), played or not.
#[allow(clippy::too_many_arguments)]
pub(super) fn play_cues(
    mut cues: MessageReader<SoundCue>,
    mut commands: Commands,
    (sounds, channels): (Res<Sounds>, Res<ChannelVolumes>),
    voices: Query<&Voice>,
    player: Query<&SmoothPosition, With<Player>>,
    turn: Res<ViewTurn>,
    ears: Ears,
    mut heard: MessageWriter<SoundHeard>,
    mut dice: ResMut<Dice>,
    mut log: ResMut<SoundLog>,
) {
    let hearer = hearer(&player, &turn);
    let mut listeners: Option<Vec<Listener>> = None;
    let mut playing: Vec<String> = voices.iter().map(|voice| voice.0.clone()).collect();
    for cue in cues.read() {
        let (mut near, way) = hearer.place(cue.at);
        if let Some(share) = cue.heard {
            near = share.min(1000) as f32 / 1000.0;
        } else if let (Some(at), Some(loudness)) = (cue.at, cue.loudness) {
            let listeners = listeners.get_or_insert_with(|| ears.listeners());
            near = best_share(ears.level(), spot_of(at), loudness, listeners) as f32 / 1000.0;
        }
        if let Some(at) = cue.at.filter(|_| cue.mark && near > 0.0) {
            let share = (near * cue.gain.clamp(0.0, 1.0) * 1000.0).round() as u32;
            heard.write(SoundHeard {
                at,
                share,
                key: cue.key.clone(),
            });
        }
        let resolved = resolve(&sounds.bank, &cue.key);
        let channel = cue.channel.or(resolved.map(|(_, entry)| entry.channel));
        let mut record = CueRecord {
            key: cue.key.clone(),
            resolved: resolved.map(|(key, _)| key.to_owned()),
            file: None,
            channel,
            at: cue.at.map(|at| at.to_array()),
            gain: 0.0,
            outcome: CueOutcome::Unmapped,
        };
        if let (Some((_, entry)), Some(channel)) = (resolved, channel) {
            let gain = entry.gain * cue.gain * near * channels.of(channel);
            let same = playing.iter().filter(|key| **key == cue.key).count();
            record.outcome = if channels.of(channel) <= 0.0 {
                CueOutcome::Silent
            } else if near <= 0.0 {
                CueOutcome::TooFar
            } else if same >= PER_KEY || playing.len() >= IN_ALL {
                CueOutcome::Limited
            } else {
                let file = &entry.files[dice.below(entry.files.len())];
                record.file = Some(file.clone());
                record.gain = gain;
                if let Some(handle) = sounds.files.get(file) {
                    let speed = pitch(entry, &mut dice);
                    spawn_voice(&mut commands, handle.clone(), gain, speed, way, &cue.key);
                }
                playing.push(cue.key.clone());
                CueOutcome::Played
            };
        }
        log.keep(record);
    }
}

/// How fast (and so how high) one play goes.
pub(super) fn pitch(entry: &BankEntry, dice: &mut Dice) -> f32 {
    1.0 + entry.pitch.clamp(0.0, 0.5) * dice.spread()
}

fn spawn_voice(
    commands: &mut Commands,
    handle: Handle<AudioSource>,
    gain: f32,
    speed: f32,
    way: Option<Vec3>,
    key: &str,
) {
    let settings = PlaybackSettings::DESPAWN
        .with_volume(Volume::Linear(gain))
        .with_speed(speed);
    let mut voice = commands.spawn((AudioPlayer::new(handle), Voice(key.to_owned())));
    match way {
        Some(way) => voice.insert((
            settings.with_spatial(true),
            Transform::from_translation(way),
        )),
        None => voice.insert(settings),
    };
}
