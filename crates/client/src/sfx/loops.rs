//! Sounds that play round and round while something holds them (rain, a
//! campfire): a `SoundLoop` on any entity plays its key's sound until the
//! component (or the entity) goes, following the channel's volume and the
//! player's place as they change.

use bevy::audio::Volume;
use bevy::prelude::*;

use super::bank::resolve;
use super::library::Sounds;
use super::log::{CueOutcome, CueRecord, SoundLog};
use super::play::{Dice, hearer, pitch};
use crate::common::{SmoothPosition, ViewTurn};
use crate::player::Player;
use crate::sound::ChannelVolumes;

/// Put on any entity to play a sound round and round while it is there.
/// `at` is where it is made on the level, in cells (none: everywhere, as
/// rain), `gain` scales how loud.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct SoundLoop {
    pub key: String,
    pub at: Option<Vec3>,
    pub gain: f32,
}

/// The audio playing for a `SoundLoop`, a child of its entity, with the
/// gain it plays at before its channel's.
#[derive(Component)]
pub(super) struct LoopVoice {
    gain: f32,
    channel: crate::common::SoundChannel,
}

/// Starts a new loop's audio once its sound is loaded.
pub(super) fn start_loops(
    mut commands: Commands,
    loops: Query<(Entity, &SoundLoop, Option<&Children>), Changed<SoundLoop>>,
    old: Query<(), With<LoopVoice>>,
    sounds: Res<Sounds>,
    channels: Res<ChannelVolumes>,
    mut dice: ResMut<Dice>,
    mut log: ResMut<SoundLog>,
) {
    for (owner, held, children) in &loops {
        for child in children.into_iter().flatten() {
            if old.contains(*child) {
                commands.entity(*child).despawn();
            }
        }
        let resolved = resolve(&sounds.bank, &held.key);
        let mut record = CueRecord {
            key: held.key.clone(),
            resolved: resolved.map(|(key, _)| key.to_owned()),
            file: None,
            channel: resolved.map(|(_, entry)| entry.channel),
            at: held.at.map(|at| at.to_array()),
            gain: 0.0,
            outcome: CueOutcome::Unmapped,
        };
        let Some((_, entry)) = resolved else {
            log.keep(record);
            continue;
        };
        let file = &entry.files[dice.below(entry.files.len())];
        let Some(handle) = sounds.files.get(file) else {
            log.keep(record);
            continue;
        };
        record.file = Some(file.clone());
        record.gain = entry.gain * held.gain;
        record.outcome = CueOutcome::Played;
        log.keep(record);
        let gain = entry.gain * held.gain;
        let settings = PlaybackSettings::LOOP
            .with_volume(Volume::Linear(gain * channels.of(entry.channel)))
            .with_speed(pitch(entry, &mut dice))
            .with_spatial(held.at.is_some());
        let voice = LoopVoice {
            gain,
            channel: entry.channel,
        };
        commands.spawn((
            AudioPlayer::new(handle.clone()),
            settings,
            voice,
            Transform::from_translation(Vec3::NEG_Z),
            ChildOf(owner),
        ));
    }
}

/// A loop's audio goes when its `SoundLoop` does.
pub(super) fn stop_loops(
    mut commands: Commands,
    mut gone: RemovedComponents<SoundLoop>,
    children: Query<&Children>,
    voices: Query<(), With<LoopVoice>>,
) {
    for owner in gone.read() {
        for child in children.get(owner).into_iter().flatten() {
            if voices.contains(*child) {
                commands.entity(*child).try_despawn();
            }
        }
    }
}

/// Loops follow their channel's volume, how far the player is from them,
/// and the side of the screen they are on.
pub(super) fn follow_loops(
    mut voices: Query<(&LoopVoice, &ChildOf, &mut Transform, Option<&mut AudioSink>)>,
    loops: Query<&SoundLoop>,
    channels: Res<ChannelVolumes>,
    player: Query<&SmoothPosition, With<Player>>,
    turn: Res<ViewTurn>,
) {
    let hearer = hearer(&player, &turn);
    for (voice, of, mut transform, sink) in &mut voices {
        let Ok(held) = loops.get(of.parent()) else {
            continue;
        };
        let (near, way) = hearer.place(held.at);
        if let Some(way) = way
            && transform.translation != way
        {
            transform.translation = way;
        }
        if let Some(mut sink) = sink {
            let wanted = Volume::Linear(voice.gain * near * channels.of(voice.channel));
            if sink.volume() != wanted {
                sink.set_volume(wanted);
            }
        }
    }
}
