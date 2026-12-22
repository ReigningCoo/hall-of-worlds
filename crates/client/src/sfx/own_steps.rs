//! Footsteps (sound effects plan PRs 2 and 4): one noise each time a foot
//! comes down (`common::Footfall`, from `animation`), by the ground under it
//! (`ground::step_key`). The player's own are as loud as the server makes
//! them for mobs (`shared::noise::Footsteps`): on Ambience normally, and
//! while sneaking on Effects with a marker, so the player hears how loud they
//! are (owner, 2026-12-21). Others' are heard by the hearing rule, as loud
//! as walking (or sneaking, for players who do), marked as the player's own
//! are.

use bevy::prelude::*;
use shared::noise::Footsteps;
use shared::spot::{CELL_SPAN, Spot};

use super::ground::step_key;
use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, Footfall, GameView, Searching, Sneaking, Sneaks, SoundChannel, SoundCue,
    SpotPosition,
};
use crate::inventory::Carried;
use crate::player::Player;

/// A place in units as one in cells, for a cue.
pub(super) fn cells_of(at: Spot) -> Vec3 {
    let span = CELL_SPAN as f32;
    Vec3::new(at.x as f32 / span, at.y as f32 / span, 0.0)
}

/// The cue for a step of the player's own at `at` by `key`, `loudness`
/// units loud.
pub(super) fn own_step_cue(key: &str, at: Spot, loudness: u32, sneaking: bool) -> SoundCue {
    let channel = match sneaking {
        true => SoundChannel::Effects,
        false => SoundChannel::Ambience,
    };
    SoundCue::noise(key, cells_of(at), loudness)
        .on(channel)
        .marked(sneaking)
}

/// Who steps: the player (with what decides their steps' loudness) or
/// anyone else seen.
type Steppers<'w, 's> = Query<'w, 's, (&'static SpotPosition, Has<Player>, Has<Sneaks>)>;

/// A cue for every foot that came down on a level.
#[allow(clippy::too_many_arguments)]
pub(super) fn footsteps(
    view: Res<State<GameView>>,
    (sneaking, searching): (Res<Sneaking>, Res<Searching>),
    (sheet, carried, dungeon): (Res<CharacterSheet>, Res<Carried>, Res<CurrentDungeon>),
    steppers: Steppers,
    mut footfalls: MessageReader<Footfall>,
    mut cues: MessageWriter<SoundCue>,
) {
    if *view.get() != GameView::Dungeon {
        footfalls.clear();
        return;
    }
    for &Footfall { owner } in footfalls.read() {
        let Ok((at, player, sneaks)) = steppers.get(owner) else {
            continue;
        };
        let cell = at.0.cell();
        let snow = dungeon.level.snow_at(cell.0, cell.1);
        let key = step_key(&dungeon, cell, snow);
        let cue = match player {
            true => {
                let steps =
                    Footsteps::of(sneaking.0, searching.0, &sheet.0.skills, &carried.0.worn);
                own_step_cue(key, at.0, steps.in_snow(snow).loudness(), sneaking.0)
            }
            false => {
                let steps = Footsteps {
                    sneaking: sneaks,
                    ..Footsteps::default()
                };
                // Marked as the player's own are: only while sneaking.
                SoundCue::noise(key, cells_of(at.0), steps.in_snow(snow).loudness())
                    .marked(sneaking.0)
            }
        };
        cues.write(cue);
    }
}
