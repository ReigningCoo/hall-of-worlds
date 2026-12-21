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
/// (`x` east, `y` south, `z` up; none for interface sounds), panned and
/// quietened by distance from the player. `gain` scales how loud it plays.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct SoundCue {
    pub key: String,
    pub at: Option<Vec3>,
    pub gain: f32,
}

impl SoundCue {
    /// A sound made nowhere in particular (the interface), at full gain.
    pub fn plain(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            at: None,
            gain: 1.0,
        }
    }

    /// A sound made at a place on the level, in cells, at full gain.
    // (Sound effects plan PR 2 sends the first world cues.)
    #[allow(dead_code)]
    pub fn at(key: impl Into<String>, at: Vec3) -> Self {
        Self {
            key: key.into(),
            at: Some(at),
            gain: 1.0,
        }
    }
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
