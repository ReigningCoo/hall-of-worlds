//! Lights as glowing discs in the scene: every `LightSource` (lanterns,
//! others' lights, and a dim grey one as far as Darkvision reaches) and the level's fixed lights (`dungeon_map::FixedGlows`:
//! candles, sconces, glowing fungi, spells' Light), missiles in flight
//! (`MovingGlows`) and the glows from outside (`Daylight`: lit town windows
//! just outside their wall, stairs open to the sky), each in its colour,
//! brighter for a longer reach, soft at their edges (`disc_material`).

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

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

/// A disc's radius, in cells.
const DISC_CELLS: f32 = 0.2;

/// How far out of its wall a lit window's disc is, in cells from the
/// window's middle.
const WINDOW_OUT: f32 = 0.6;

/// One disc, reused frame to frame.
#[derive(Component)]
pub(super) struct Disc;

/// A light to draw: where (world `x`, `z`), its colour (linear) and reach.
type Glow = (Vec2, Vec3, u32);

/// Puts a disc on every light, making or hiding discs as their number changes.
#[allow(clippy::type_complexity)]
pub(super) fn sync_discs(
    mut commands: Commands,
    (tuning, heights, grid): (Res<Tuning>, Res<DrawnGround>, Res<ProbeGrid>),
    sources: Query<(&LightSource, &SmoothPosition)>,
    (fixed, flying, daylight): (Res<FixedGlows>, Res<MovingGlows>, Res<Daylight>),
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
    let disc = DISC_CELLS * CELL_SIZE;
    let side = square_side(disc, pixel);
    let origin = heights.origin;
    let moving = sources.iter().flat_map(|(light, at)| {
        let place = origin.cells(at.x, at.y) * CELL_SIZE;
        let colour = LinearRgba::from(light.colour).to_vec3();
        let lit = (light.radius > 0).then_some((place, colour, light.radius));
        let dim = (light.darkvision > light.radius).then_some((
            place,
            DARKVISION_LIGHT,
            light.darkvision,
        ));
        lit.into_iter().chain(dim)
    });
    let staying = fixed
        .0
        .iter()
        .map(|&((x, y), radius, colour)| (origin.cell(x, y) * CELL_SIZE, colour, radius));
    let missiles = flying
        .0
        .iter()
        .map(|&(place, colour)| (place, colour, MISSILE_REACH));
    let outside = daylight.glows.iter().map(|&((x, y), way, radius, colour)| {
        let out = way.map_or(Vec2::ZERO, |(dx, dy)| Vec2::new(dx as f32, dy as f32));
        let place = (origin.cell(x, y) + out * WINDOW_OUT) * CELL_SIZE;
        (place, colour, radius)
    });
    let glows: Vec<Glow> = moving
        .chain(staying)
        .chain(missiles)
        .chain(outside)
        .collect();
    let mut shown = 0;
    for (mut transform, mut visibility, material) in &mut discs {
        let Some(&(place, colour, radius)) = glows.get(shown) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        shown += 1;
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation = Vec3::new(place.x, -place.y, 1.0);
        transform.scale = Vec3::new(side, side, 1.0);
        // A disc fills about DISC_CELLS / (π d) of the rays from d cells
        // away, so this gives `strength` of its colour at its own radius.
        let reach = std::f32::consts::PI * radius as f32 / DISC_CELLS;
        let glow = colour * tuning.strength * reach;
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
    for &(place, _, _) in glows.iter().skip(shown) {
        commands.spawn((
            Disc,
            Mesh2d(square.clone()),
            MeshMaterial2d(materials.add(DiscMaterial::default())),
            Transform::from_xyz(place.x, -place.y, 1.0).with_scale(Vec3::new(side, side, 1.0)),
            RenderLayers::layer(SCENE_LAYER),
        ));
    }
}
