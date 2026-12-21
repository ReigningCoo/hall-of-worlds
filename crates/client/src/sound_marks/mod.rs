//! Sound markers (sound effects plan PR 2): each sound heard on the level
//! (`common::SoundHeard`, sent by `sfx` whatever the volumes) drawn where it
//! was made, as a translucent white circle with arcs either side and a
//! waveform either side, facing the camera, showing as loud as it was heard
//! and fading over a second; pinned at the screen's edge when made off it.
//! Settings' Sound Markers decides when (Off, Only Sneaking, On). See
//! `docs/context/client/sound_marks.md`.

mod look;
mod material;
mod pins;
mod spawn;

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::common::GameView;

pub struct SoundMarksPlugin;

impl Plugin for SoundMarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<material::MarkMaterial>::default())
            .init_resource::<spawn::MarkQuad>()
            .add_systems(
                Update,
                (spawn::take_heard, spawn::expire_marks)
                    .chain()
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(
                PostUpdate,
                // Placed before the interface's layout, or pins show a frame late.
                pins::show_pins
                    .after(TransformSystems::Propagate)
                    .before(bevy::ui::UiSystems::Layout)
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(OnExit(GameView::Dungeon), spawn::clear_marks);
    }
}

#[cfg(test)]
mod tests;
