//! Fixed lights: lights that stay where they are on a level (glowing fungus
//! patches, lava and candles: sconces, chandeliers, table candles; spots a
//! spell's Light lit), worked out once and kept until the level, the hour or
//! the lit spots change, for `radiance` to draw. Only the floor the player is on.

use bevy::prelude::*;

use crate::common::{CurrentDungeon, ServerClock};

mod candles;
mod fungi;
mod lava;
mod spell;

pub(super) use spell::{SpellLights, follow_spell_lights};

/// A light that stays where it is on a level.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FixedLight {
    pub(super) cell: (i64, i64),
    /// How far it reaches, in cells.
    pub(super) radius: u32,
    /// Its colour and strength, as linear RGB (1 is full light).
    pub(super) colour: Vec3,
}

/// The level's fixed lights one by one, for drawing them in other ways
/// (`radiance`): each light's cell, reach in cells and linear colour. Changes
/// only when one of them does.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct FixedGlows(pub Vec<((i64, i64), u32, Vec3)>);

/// Cells glowing all over for `radiance` (lava), each with its linear
/// colour: drawn as areas (`FixedGlows` leaves them out).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct GlowingCells(pub Vec<((i64, i64), Vec3)>);

/// Missiles in flight as lights for `radiance` (the cell light has none):
/// each bolt's place drawn (world `x`, `z`) and its core's linear colour,
/// kept by `spell_fx`'s `draw_bolts`, empty with none flying.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct MovingGlows(pub Vec<(Vec2, Vec3)>);

/// Works the lights out again when the level, the game hour or the lit spots
/// change.
pub(super) fn update_fixed_lights(
    dungeon: Res<CurrentDungeon>,
    clock: Res<ServerClock>,
    spells: Res<SpellLights>,
    (mut glows, mut areas): (ResMut<FixedGlows>, ResMut<GlowingCells>),
    mut worked_out: Local<Option<u64>>,
) {
    let now = clock.minutes.max(0.0) as u64;
    let hour = Some(now / 60);
    if *worked_out == hour && !dungeon.is_changed() && !spells.is_changed() {
        return;
    }
    *worked_out = hour;
    let mut lights = fungi::fungus_lights(&dungeon.level, now);
    lights.extend(candles::candle_lights(&dungeon.level));
    lights.extend(spells.lights());
    let each = lights.iter().map(|it| (it.cell, it.radius, it.colour));
    glows.set_if_neq(FixedGlows(each.collect()));
    areas.set_if_neq(GlowingCells(lava::lava_cells(&dungeon.level)));
}

#[cfg(test)]
mod lava_tests;
#[cfg(test)]
mod tests;
