//! The light from outside as radiance takes it (radiance cascades plan PR 5):
//! the sky's light now, which cells are under the sky, and what glows from
//! outside in, town windows lit at night and stairs open to the sky.
//! `radiance` draws the open cells into its scene, so the cascades carry
//! daylight in through doorways, windows and skylights as they carry a
//! lamp's light.

use bevy::prelude::*;
use shared::dungeon::{Cell, Level};

use super::super::daylight::{
    OutsideLight, STAIRS_REACH, TownLights, WINDOW_LIGHT, open_air, under_sky,
};
use super::super::town::window_faces;
use crate::common::{CurrentDungeon, Lightning};

/// A glow from outside: its cell, the way it shines (from a town window
/// out onto the street; none from stairs, which light all round), its
/// reach in cells and its linear colour.
pub type OutsideGlow = ((i64, i64), Option<(i64, i64)>, u32, Vec3);

/// The light from outside on the level, for radiance.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Daylight {
    /// The sky's light on open ground now, lightning included (linear).
    pub sky: Vec3,
    /// A town: under the sky all over, as the cell light has it.
    pub town: bool,
    /// All in the open apart from its buildings: water and lava too.
    pub open_air: bool,
    /// Lit town windows and stairs open to the sky.
    pub glows: Vec<OutsideGlow>,
}

impl Daylight {
    /// Whether the sky is over the cell at `(x, y)`.
    pub fn under_sky(&self, level: &Level, x: i64, y: i64) -> bool {
        self.town || under_sky(level.cell(x, y), self.open_air)
    }
}

/// Keeps `Daylight` up to date with the outside light, the level and its
/// lit windows.
pub(super) fn follow_daylight(
    outside: Res<OutsideLight>,
    lightning: Res<Lightning>,
    dungeon: Res<CurrentDungeon>,
    town_lights: Res<TownLights>,
    mut daylight: ResMut<Daylight>,
) {
    let changed = outside.is_changed()
        || lightning.is_changed()
        || dungeon.is_changed()
        || town_lights.is_changed();
    if !changed {
        return;
    }
    let town = dungeon.is_town();
    let mut glows: Vec<OutsideGlow> = Vec::new();
    if town {
        glows.extend(lit_windows(&dungeon, &town_lights));
    }
    let sky = outside.in_flash(lightning.0);
    for stair in dungeon.stairs.iter().filter(|stair| stair.open_to_sky) {
        let reach = STAIRS_REACH as u32;
        glows.push(((stair.x, stair.y), None, reach, sky));
    }
    let wanted = Daylight {
        sky,
        town,
        open_air: open_air(&dungeon),
        glows,
    };
    daylight.set_if_neq(wanted);
}

/// Every window of a building with its lights on, shining out of the wall
/// the way it faces.
/// How far a lit window's light reaches on Radiance, in cells: further than
/// the cell light's `WINDOW_REACH`, as a disc's light falls off sooner and a
/// moonlit street is already bright.
const WINDOW_GLOW_REACH: u32 = 5;

fn lit_windows(dungeon: &CurrentDungeon, lights: &TownLights) -> Vec<OutsideGlow> {
    let level = &dungeon.level;
    let mut glows = Vec::new();
    for building in dungeon
        .buildings
        .iter()
        .filter(|b| lights.0.contains(&b.id))
    {
        for rect in &building.rects {
            for y in rect.y..rect.y + rect.height {
                for x in rect.x..rect.x + rect.width {
                    if level.cell(x, y) != Cell::BlindWindow {
                        continue;
                    }
                    if let Some(way) = window_faces(level, (x, y)) {
                        glows.push(((x, y), Some(way), WINDOW_GLOW_REACH, WINDOW_LIGHT));
                    }
                }
            }
        }
    }
    glows
}

#[cfg(test)]
mod tests;
