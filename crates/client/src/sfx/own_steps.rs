//! The player's own footsteps (sound effects plan PR 2): one noise a cell
//! stepped into on a level, as loud as the server makes them for mobs
//! (`shared::noise::Footsteps`). On Ambience normally; while sneaking on
//! Effects with a marker, so the player hears how loud they are (owner,
//! 2026-12-21).

use bevy::prelude::*;
use shared::noise::Footsteps;
use shared::spot::{CELL_SPAN, Spot};

use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, GameView, Searching, Sneaking, SoundChannel, SoundCue, SpotPosition,
};
use crate::inventory::Carried;
use crate::player::Player;

/// The key the player's own steps are played by.
pub(super) const OWN_STEP: &str = "step.own";

/// The cell the player last stood in on a level.
#[derive(Resource, Default)]
pub(super) struct LastStep(Option<(i64, i64)>);

/// The cue for a step of the player's own at `at`, `loudness` units loud.
pub(super) fn own_step_cue(at: Spot, loudness: u32, sneaking: bool) -> SoundCue {
    let span = CELL_SPAN as f32;
    let place = Vec3::new(at.x as f32 / span, at.y as f32 / span, 0.0);
    let channel = match sneaking {
        true => SoundChannel::Effects,
        false => SoundChannel::Ambience,
    };
    SoundCue::noise(OWN_STEP, place, loudness)
        .on(channel)
        .marked(sneaking)
}

/// A cue each time the player steps into another cell on a level.
#[allow(clippy::too_many_arguments)]
pub(super) fn own_steps(
    view: Res<State<GameView>>,
    (sneaking, searching): (Res<Sneaking>, Res<Searching>),
    (sheet, carried, dungeon): (Res<CharacterSheet>, Res<Carried>, Res<CurrentDungeon>),
    player: Query<&SpotPosition, With<Player>>,
    mut last: ResMut<LastStep>,
    mut cues: MessageWriter<SoundCue>,
) {
    let at = player.single().ok().map(|at| at.0);
    let Some(at) = at.filter(|_| *view.get() == GameView::Dungeon) else {
        last.0 = None;
        return;
    };
    let cell = at.cell();
    let was = last.0.replace(cell);
    if was.is_none_or(|was| was == cell) {
        return;
    }
    let steps = Footsteps::of(sneaking.0, searching.0, &sheet.0.skills, &carried.0.worn)
        .in_snow(dungeon.level.snow_at(cell.0, cell.1));
    cues.write(own_step_cue(at, steps.loudness(), sneaking.0));
}
