//! Sound settings: the player's volumes (Settings, Audio), kept in
//! `Preferences`, and whether this run plays sound at all (`HOW_SOUND`,
//! `HOW_MUSIC`, read by `sound`).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// The volumes chosen in Settings, Audio, as percentages, each with its mute.
/// General is everything the game plays; Music and the sound effects'
/// channels (Effects, Ambience, Interface) are each a share of that.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct AudioPrefs {
    pub general: u8,
    pub general_muted: bool,
    pub music: u8,
    pub music_muted: bool,
    pub effects: u8,
    pub effects_muted: bool,
    pub ambience: u8,
    pub ambience_muted: bool,
    pub interface: u8,
    pub interface_muted: bool,
    /// When sound markers are drawn (Sound Markers).
    pub markers: SoundMarkers,
}

/// When sound markers are drawn where heard sounds were made (Settings,
/// Audio, Sound Markers): never, only while the player sneaks, or always.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SoundMarkers {
    Off,
    OnlySneaking,
    #[default]
    On,
}

impl SoundMarkers {
    /// Whether markers are drawn now, the player sneaking or not.
    pub fn shown(self, sneaking: bool) -> bool {
        match self {
            Self::Off => false,
            Self::OnlySneaking => sneaking,
            Self::On => true,
        }
    }
}

/// The channel a sound effect plays on, each with its own volume in
/// Settings, Audio.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SoundChannel {
    /// What happens in the world: blows, doors, spells, footsteps heard.
    #[default]
    Effects,
    /// The world's background: rain, wind, fires, the player's own steps.
    Ambience,
    /// The interface: buttons, tabs, panels, notices.
    Interface,
}

/// A sound effect wanted, by its dotted key (`ui.press`, `step.grass`,
/// `combat.hit.cut.metal`): `sfx` plays what its sound banks have for the
/// key, or for the nearest parent key that has something (`combat.hit.cut`,
/// then `combat.hit`), and nothing if none does, so a hook can be in place
/// before it has a sound. `at` is where it was made on the level, in cells
/// (`x` east, `y` south, `z` up; none for interface sounds). `gain` scales how
/// loud it plays.
///
/// A cue with a `loudness` (how far it carries in the open for normal
/// hearing, in units, 240 a cell: `shared::noise::Noise::loudness`) is heard by
/// the hearing rule (`shared::noise::heard_share`): the player, and their own
/// companions and group members near, each with their own hearing, the
/// loudest of them deciding how loud it plays; heard by none, it plays
/// nothing. One without is quietened by distance from the player alone.
/// One `heard` already (the server's `ServerMessage::Sound`) plays as loud as
/// that, per mille. `channel` puts it on another channel than its bank
/// entry's; `mark` draws a sound marker where it was made (`SoundHeard`), on
/// for cues on the level.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct SoundCue {
    pub key: String,
    pub at: Option<Vec3>,
    pub gain: f32,
    pub loudness: Option<u32>,
    pub heard: Option<u32>,
    pub channel: Option<SoundChannel>,
    pub mark: bool,
}

impl SoundCue {
    /// A sound made nowhere in particular (the interface), at full gain.
    pub fn plain(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            at: None,
            gain: 1.0,
            loudness: None,
            heard: None,
            channel: None,
            mark: false,
        }
    }

    /// A sound made at a place on the level, in cells, at full gain,
    /// quietened by distance alone.
    pub fn at(key: impl Into<String>, at: Vec3) -> Self {
        Self {
            at: Some(at),
            mark: true,
            ..Self::plain(key)
        }
    }

    /// A noise made at a place on the level, in cells, carrying `loudness`
    /// units: heard by the hearing rule.
    pub fn noise(key: impl Into<String>, at: Vec3, loudness: u32) -> Self {
        Self {
            loudness: Some(loudness),
            ..Self::at(key, at)
        }
    }

    /// A sound made at a place on the level, in cells, that was heard
    /// `share` per mille loud (the server's word): played as loud as that.
    pub fn heard(key: impl Into<String>, at: Vec3, share: u32) -> Self {
        Self {
            heard: Some(share),
            ..Self::at(key, at)
        }
    }

    /// The same on `channel`, whatever its bank entry says.
    pub fn on(self, channel: SoundChannel) -> Self {
        Self {
            channel: Some(channel),
            ..self
        }
    }

    /// The same with its marker drawn or not.
    pub fn marked(self, mark: bool) -> Self {
        Self { mark, ..self }
    }
}

/// A sound made on the level that was heard (sound effects plan PR 2): where
/// it was made, in cells, how loud it was heard, per mille (the loudest any
/// listener heard it), and its key. Sent by `sfx` for every marked cue heard,
/// whatever the volumes and whether or not it has a sound, so `sound_marks`
/// draws its marker with sound muted too. Never for interface sounds.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct SoundHeard {
    pub at: Vec3,
    pub share: u32,
    pub key: String,
}

impl Default for AudioPrefs {
    fn default() -> Self {
        Self {
            general: 100,
            general_muted: false,
            music: 60,
            music_muted: false,
            effects: 80,
            effects_muted: false,
            ambience: 60,
            ambience_muted: false,
            interface: 50,
            interface_muted: false,
            markers: SoundMarkers::On,
        }
    }
}

/// Whether this run may play sound: `sound` for anything (`HOW_SOUND`),
/// `music` for music only (`HOW_MUSIC`). Read once at the start; both on
/// unless `sound` says otherwise.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SoundSwitches {
    pub sound: bool,
    pub music: bool,
}

impl Default for SoundSwitches {
    fn default() -> Self {
        Self {
            sound: true,
            music: true,
        }
    }
}

impl SoundSwitches {
    /// Whether music may play: sound on, and music on.
    pub fn music_on(self) -> bool {
        self.sound && self.music
    }
}
