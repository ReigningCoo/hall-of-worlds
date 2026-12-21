//! Sound: whether this run plays any (`HOW_SOUND`, `HOW_MUSIC`, into
//! `common::SoundSwitches`), and the volumes chosen in Settings, Audio, put
//! into play: General as Bevy's `GlobalVolume`, Music as `MusicVolume` for
//! whatever plays music, and the sound effects' channels (Effects, Ambience,
//! Interface) as `ChannelVolumes` for `sfx`.

mod switches;
mod volume;

pub use volume::{ChannelVolumes, MusicVolume};

use bevy::prelude::*;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(switches::from_environment())
            .init_resource::<MusicVolume>()
            .init_resource::<ChannelVolumes>()
            .add_systems(Update, volume::apply_volumes);
    }
}

#[cfg(test)]
mod tests;
