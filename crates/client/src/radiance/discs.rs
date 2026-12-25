//! Lights as glowing discs in the scene: every `LightSource` (lanterns,
//! others' lights, and a dim grey one as far as Darkvision reaches) and the level's fixed lights (`dungeon_map::FixedGlows`:
//! candles, sconces, glowing fungi, spells' Light), missiles in flight
//! (`MovingGlows`) and the glows from outside (`Daylight`: lit town windows
//! just outside their wall, stairs open to the sky), each in its colour,
//! brighter for a longer reach, soft at their edges (`disc_material`).
//! Moving lights have wider discs than fixed ones (`Tuning::disc_moving`), so
//! as they move the same rays keep catching them and their light stays whole
//! instead of breaking into blotches; a wider disc is dimmer (`disc_gain`),
//! giving the same light round it, only softer.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::direct::{DirectLights, MOST_DIRECT, Moving};
use super::disc_material::{DiscMaterial, DiscParams, square_side};
use super::tuning::Tuning;
use super::{SCENE_LAYER, SCENE_PER_PROBE};
use crate::common::{DrawnGround, LightSource, SmoothPosition};
use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::radiance_floors::{Daylight, FixedGlows, MovingGlows, ProbeGrid};

/// How far a missile's light reaches, in cells.
const MISSILE_REACH: u32 = 3;

/// How Darkvision shows the dark past a light (`LightSource::darkvision`):
/// a dim, cool grey, without colour.
const DARKVISION_LIGHT: Vec3 = Vec3::new(0.32, 0.36, 0.4);

/// How far out of its wall a lit window's disc is, in cells from the
/// window's middle.
const WINDOW_OUT: f32 = 0.6;

/// Lights glowing less than this in the scene get no disc: a black pixel there
/// is a wall, so a disc with no light in it (a stair open to a night sky with
/// nothing up) would block the light of whoever stands on it. Far too dim to
/// see, and well over what 8 bits keep (`Tuning::packed`).
const LEAST_GLOW: f32 = 0.05;

/// One disc, reused frame to frame.
#[derive(Component)]
pub(super) struct Disc;

/// A light to draw: where (world `x`, `z`), its colour (linear), reach, and
/// its disc's radius in cells (`Tuning::disc_moving` or `disc_fixed`).
type Glow = (Vec2, Vec3, u32, f32);

/// How much a light glows in the scene, at `Tuning::strength`; none if too
/// little to draw (`LEAST_GLOW`).
fn glow_in_scene(colour: Vec3, reach: u32, cells: f32, strength: f32) -> Option<Vec3> {
    let glow = colour * strength * disc_gain(reach, cells);
    (glow.max_element() >= LEAST_GLOW).then_some(glow)
}

/// Puts a disc on every light, making or hiding discs as their number changes.
#[allow(clippy::type_complexity)]
pub(super) fn sync_discs(
    mut commands: Commands,
    (tuning, heights, grid): (Res<Tuning>, Res<DrawnGround>, Res<ProbeGrid>),
    sources: Query<(&LightSource, &SmoothPosition)>,
    (fixed, flying, daylight, mut direct): (
        Res<FixedGlows>,
        Res<MovingGlows>,
        Res<Daylight>,
        ResMut<DirectLights>,
    ),
    mut discs: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<DiscMaterial>,
        ),
        With<Disc>,
    >,
    (mut materials, mut meshes): (ResMut<Assets<DiscMaterial>>, ResMut<Assets<Mesh>>),
    mut square: Local<Option<Handle<Mesh>>>,
) {
    let Some(placed) = grid.0 else {
        return;
    };
    let pixel = placed.spacing() / SCENE_PER_PROBE as f32;
    let (small, large) = (tuning.disc_fixed, tuning.disc_moving);
    let origin = heights.origin;
    let moving = sources.iter().flat_map(|(light, at)| {
        let place = origin.cells(at.x, at.y) * CELL_SIZE;
        let colour = LinearRgba::from(light.colour).to_vec3();
        let lit = (light.radius > 0).then_some(Moving {
            place,
            colour,
            reach: light.radius,
            sight: false,
        });
        let dim = (light.darkvision > light.radius).then_some(Moving {
            place,
            colour: DARKVISION_LIGHT,
            reach: light.darkvision,
            sight: true,
        });
        lit.into_iter().chain(dim)
    });
    let missiles = flying.0.iter().map(|&(place, colour)| Moving {
        place,
        colour,
        reach: MISSILE_REACH,
        sight: false,
    });
    let mut moving: Vec<Moving> = moving.chain(missiles).collect();
    let lit_directly = if tuning.direct {
        let middle = (placed.min + placed.max) / 2.0;
        moving.sort_by(|a, b| {
            (a.place.distance_squared(middle)).total_cmp(&b.place.distance_squared(middle))
        });
        moving.drain(..moving.len().min(MOST_DIRECT)).collect()
    } else {
        Vec::new()
    };
    direct.set_if_neq(DirectLights(lit_directly));
    let moving = moving
        .into_iter()
        .map(|it| (it.place, it.colour, it.reach, large));
    let staying = fixed
        .0
        .iter()
        .map(|&((x, y), radius, colour)| (origin.cell(x, y) * CELL_SIZE, colour, radius, small));
    let outside = daylight.glows.iter().map(|&((x, y), way, radius, colour)| {
        let out = way.map_or(Vec2::ZERO, |(dx, dy)| Vec2::new(dx as f32, dy as f32));
        let place = (origin.cell(x, y) + out * WINDOW_OUT) * CELL_SIZE;
        (place, colour, radius, small)
    });
    let lit = moving.chain(staying).chain(outside);
    let glows: Vec<(Vec2, Vec3, f32)> = lit
        .filter_map(|(place, colour, reach, cells): Glow| {
            glow_in_scene(colour, reach, cells, tuning.strength).map(|glow| (place, glow, cells))
        })
        .collect();
    let mut shown = 0;
    for (mut transform, mut visibility, material) in &mut discs {
        let Some(&(place, glow, cells)) = glows.get(shown) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown += 1;
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation = Vec3::new(place.x, -place.y, 1.0);
        let disc = cells * CELL_SIZE;
        let side = square_side(disc, pixel);
        transform.scale = Vec3::new(side, side, 1.0);
        let wanted = DiscParams::new(glow, disc, pixel, tuning.packed);
        if materials
            .get(&material.0)
            .is_some_and(|it| it.params != wanted)
            && let Some(mut stored) = materials.get_mut(&material.0)
        {
            stored.params = wanted;
        }
    }
    let square = square.get_or_insert_with(|| meshes.add(Rectangle::new(1.0, 1.0)));
    for &(place, _, cells) in glows.iter().skip(shown) {
        let side = square_side(cells * CELL_SIZE, pixel);
        commands.spawn((
            Disc,
            Mesh2d(square.clone()),
            MeshMaterial2d(materials.add(DiscMaterial::default())),
            Transform::from_xyz(place.x, -place.y, 1.0).with_scale(Vec3::new(side, side, 1.0)),
            RenderLayers::layer(SCENE_LAYER),
        ));
    }
}

/// How much a disc of `cells` radius glows for a light of `reach` cells,
/// times `Tuning::strength`: a ray meets a disc by its width, so a disc fills
/// about `cells / (π d)` of the rays from `d` cells away, and this gives
/// `strength` of its colour at its reach whatever the disc's size.
pub(super) fn disc_gain(reach: u32, cells: f32) -> f32 {
    std::f32::consts::PI * reach as f32 / cells
}

#[cfg(test)]
mod tests;
