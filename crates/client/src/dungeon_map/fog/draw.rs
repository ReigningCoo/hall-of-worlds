//! Keeping the fog drawn: its mesh under the scene, the field eased and
//! put in its picture, the slices built again when the cells with fog
//! change, and the material told where everything lies.

use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::ImageSampler;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::super::CELL_SIZE;
use super::super::parts::DungeonScene;
use super::super::radiance_floors::{MaskArea, ModelPlace, wanted};
use super::super::sight_lines::MaskCamera;
use super::field::{CellRect, FogField, Mist};
use super::material::{FogMaterial, FogParams};
use super::slices::{HEIGHTS, covered, slices};
use super::spell::SpellFog;
use crate::common::{
    CurrentDungeon, DrawOrigin, DrawnGround, Preferences, RadianceLight, SmoothPosition,
};
use crate::player::Player;

/// The longest step the fog eases in one frame, in seconds.
const LONGEST_STEP: f32 = 0.25;
/// How far the player moves, in cells, before the material is told.
const VIEWER_STEP: f32 = 0.25;

/// How many cells before the wisps' place on the level wraps, so it stays
/// exact: `fog.wesl`'s noise fits it whole (its `WISP` cells a noise cell, and
/// its `PERIOD` in both of its layers), so nothing jumps there.
pub(super) const WISP_SPAN: i64 = 4000;

/// Where the drawing origin is on the level, in world units, wrapped.
pub(super) fn wisp_shift(origin: DrawOrigin) -> Vec2 {
    let wrapped = |at: i64| at.rem_euclid(WISP_SPAN) as f32 * CELL_SIZE;
    Vec2::new(wrapped(origin.x), wrapped(origin.y))
}

/// The fog's mesh, and what it was last built over.
#[derive(Component, Default)]
pub(super) struct FogPart {
    built: Option<(CellRect, Vec<bool>)>,
    /// The field it last looked at: its rectangle, and how often its picture
    /// had been written.
    looked: Option<(Option<CellRect>, u32)>,
}

/// Adds the fog's (empty, hidden) mesh under the scene once both are there.
pub(super) fn spawn_fog(
    mut commands: Commands,
    scene: Query<Entity, With<DungeonScene>>,
    mask: Query<&RenderTarget, With<MaskCamera>>,
    existing: Query<(), With<FogPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FogMaterial>>,
) {
    if !existing.is_empty() {
        return;
    }
    let (Some(scene), Some(RenderTarget::Image(mask))) = (scene.iter().next(), mask.iter().next())
    else {
        return;
    };
    commands.entity(scene).with_child((
        FogPart::default(),
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(0.0)))),
        MeshMaterial3d(materials.add(FogMaterial {
            mask: Some(mask.handle.clone()),
            ..default()
        })),
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
    ));
}

/// Moves the field onto the mask's area, eases it towards the fog now and
/// puts it in its picture.
pub(super) fn update_field(
    (dungeon, ground, area): (Res<CurrentDungeon>, Res<DrawnGround>, Res<MaskArea>),
    (mut spell, mut field): (ResMut<SpellFog>, ResMut<FogField>),
    time: Res<Time>,
    mut images: ResMut<Assets<Image>>,
) {
    let forgot = spell.moved;
    if forgot {
        spell.moved = false;
        field.forget();
    }
    let level = &dungeon.level;
    let rect = area
        .0
        .and_then(|area| CellRect::over(area, ground.origin, level.bounds()));
    let refitted = rect != field.rect;
    field.refit(rect);
    let Some(rect) = rect else {
        return;
    };
    let foggy = level.outdoor_fog() > 0 || !spell.is_empty();
    if !foggy && !field.any() && field.image.is_some() && !(refitted || forgot) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let seconds = time.delta_secs().min(LONGEST_STEP);
    let changed = field.ease(|cell| Mist::of(level, &spell, cell, now), seconds);
    if !(changed || refitted || forgot || field.image.is_none()) {
        return;
    }
    let now = picture(rect, field.texels());
    match field.image.clone() {
        Some(handle) => {
            let Some(mut image) = images.get_mut(&handle) else {
                return;
            };
            *image = now;
        }
        None => field.image = Some(images.add(now)),
    }
    field.written = field.written.wrapping_add(1);
}

/// A picture of the field over `rect`.
fn picture(rect: CellRect, texels: Vec<u8>) -> Image {
    let size = Extent3d {
        width: rect.width as u32,
        height: rect.height as u32,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        texels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

/// Builds the slices again when the cells with fog change, shows them only
/// while there are any, and tells the material where everything lies.
#[allow(clippy::too_many_arguments)]
pub(super) fn update_fog(
    (field, ground, area): (Res<FogField>, Res<DrawnGround>, Res<MaskArea>),
    (light, dungeon, place): (Res<RadianceLight>, Res<CurrentDungeon>, Res<ModelPlace>),
    preferences: Res<Preferences>,
    player: Query<&SmoothPosition, With<Player>>,
    mut part: Query<(
        &mut FogPart,
        &Mesh3d,
        &MeshMaterial3d<FogMaterial>,
        &mut Visibility,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FogMaterial>>,
    mut viewer: Local<Vec2>,
) {
    let Some((mut part, mesh, material, mut visibility)) = part.iter_mut().next() else {
        return;
    };
    // Which cells have fog can only have changed with the field's picture.
    let looked = Some((field.rect, field.written));
    let look = ground.is_changed() || part.looked != looked;
    let wanted_cells = look.then(|| field.rect.map(|rect| (rect, covered(&field))));
    part.looked = looked;
    if let Some(wanted_cells) = wanted_cells
        && (ground.is_changed() || part.built != wanted_cells)
    {
        let mesh_now = wanted_cells
            .as_ref()
            .and_then(|(rect, cells)| slices(*rect, cells, &ground));
        let shown = mesh_now.is_some();
        if let Some(mut stored) = meshes.get_mut(&mesh.0) {
            *stored = mesh_now.unwrap_or_else(|| Mesh::from(Cuboid::from_length(0.0)));
        }
        part.built = wanted_cells;
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let (Some(rect), Some((mask_min, mask_max))) = (field.rect, area.0) else {
        return;
    };
    if let Ok(position) = player.single() {
        let at = ground.origin.cells(position.x, position.y) * CELL_SIZE;
        if at.distance(*viewer) > VIEWER_STEP * CELL_SIZE {
            *viewer = at;
        }
    }
    let lit = wanted(&light, &dungeon).filter(|_| place.0.is_some());
    let corner = (ground.origin.cell(rect.x, rect.y) - Vec2::splat(0.5)) * CELL_SIZE;
    let size = Vec2::new(rect.width as f32, rect.height as f32) * CELL_SIZE;
    let shift = wisp_shift(ground.origin);
    let params = FogParams {
        field_place: place_of(corner, size),
        mask_place: place_of(mask_min, mask_max - mask_min),
        viewer: Vec4::new(
            viewer.x,
            viewer.y,
            if preferences.graphics.reduce_motion {
                0.0
            } else {
                1.0
            },
            if lit.is_some() { 1.0 } else { 0.0 },
        ),
        slices: Vec4::new(HEIGHTS.len() as f32, shift.x, shift.y, 0.0),
    };
    let textures = (
        field.image.clone(),
        lit.as_ref().and(place.0.clone()),
        lit.map(|lit| lit.light),
    );
    let stale = materials.get(&material.0).is_some_and(|now| {
        now.params != params
            || (now.field.clone(), now.place.clone(), now.light.clone()) != textures
    });
    if stale && let Some(mut now) = materials.get_mut(&material.0) {
        now.params = params;
        (now.field, now.place, now.light) = textures;
    }
}

/// A rectangle's corner and one over its size, for the shader.
fn place_of(corner: Vec2, size: Vec2) -> Vec4 {
    let per_unit = size.max(Vec2::ONE).recip();
    Vec4::new(corner.x, corner.y, per_unit.x, per_unit.y)
}
