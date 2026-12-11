//! Place's ghost (woodwork plan PR 6): while `ClickMode::PlaceOwn` is on,
//! the floor cell under the pointer (or a dragging finger) goes into
//! `common::PlacingGhost` for `place_furniture` to make the piece there, and
//! that piece is drawn as a see-through box over its cells, with a darker
//! strip along its front: wood where it may go, red where not.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::furniture::Piece;

use super::furniture::TABLE_TOP;
use super::ground_hit::Ground;
use super::{CELL_SIZE, DungeonScene};
use crate::common::{ClickMode, DrawOrigin, DrawnGround, PlacingGhost, PointerPosition};
use crate::dom::Hit;
use crate::view3d::ViewCamera;

/// How see-through the ghost is.
const ALPHA: f32 = 0.5;
/// How tall its box is, and a piece standing on a table's.
const HEIGHT: f32 = CELL_SIZE * 0.45;
const ON_TOP: f32 = CELL_SIZE * 0.2;

/// The cell under the pointer while placing, none over the interface.
pub(super) fn follow_pointer(
    mode: Res<ClickMode>,
    pointer: Res<PointerPosition>,
    hit: Res<Hit>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    heights: Res<DrawnGround>,
    mut ghost: ResMut<PlacingGhost>,
) {
    let (camera, camera_transform) = *camera;
    let under = pointer
        .0
        .filter(|_| *mode == ClickMode::PlaceOwn && hit.target.is_none())
        .and_then(|cursor| camera.viewport_to_world(camera_transform, cursor).ok())
        .and_then(|ray| super::picking::floor_cell(ray, Ground(Some(&heights))));
    if ghost.under != under {
        ghost.under = under;
    }
}

/// The ghost as drawn, and its looks: wood, refused, its front.
#[derive(Default)]
pub(super) struct Drawn {
    entity: Option<Entity>,
    looks: Option<[Handle<StandardMaterial>; 3]>,
}

/// Its box (lowest corner, highest) in the world on flat ground, and the
/// strip along its front.
fn boxes(piece: &Piece, origin: DrawOrigin) -> [(Vec3, Vec3); 2] {
    let (width, height) = (f32::from(piece.size.0), f32::from(piece.size.1));
    let corner = origin.cell(piece.at.0, piece.at.1) - Vec2::splat(0.5);
    let (x, z) = (corner.x, corner.y);
    let (low_y, high_y) = match piece.furniture.stands_on_furniture() {
        true => (TABLE_TOP, TABLE_TOP + ON_TOP),
        false => (0.0, HEIGHT),
    };
    let low = Vec3::new(x * CELL_SIZE, low_y, z * CELL_SIZE);
    let high = Vec3::new((x + width) * CELL_SIZE, high_y, (z + height) * CELL_SIZE);
    // The front: a tenth of a cell inside the side it faces.
    let (dx, dy) = piece.facing.beside((0, 0));
    let strip = CELL_SIZE * 0.1;
    let front = match (dx, dy) {
        (1, _) => (Vec3::new(high.x - strip, low.y, low.z), high),
        (-1, _) => (low, Vec3::new(low.x + strip, high.y, high.z)),
        (_, 1) => (Vec3::new(low.x, low.y, high.z - strip), high),
        _ => (low, Vec3::new(high.x, high.y, low.z + strip)),
    };
    [
        (low, high),
        (front.0 + Vec3::Y * 2.0, front.1 + Vec3::Y * 2.0),
    ]
}

/// Draws the ghost again whenever it changes.
pub(super) fn draw_ghost(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    (ghost, mode): (Res<PlacingGhost>, Res<ClickMode>),
    heights: Res<DrawnGround>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut drawn: Local<Drawn>,
) {
    if !ghost.is_changed() && !heights.is_changed() && !mode.is_changed() {
        return;
    }
    if let Some(entity) = drawn.entity.take() {
        commands.entity(entity).despawn();
    }
    let (Some(piece), Some(fits)) = (&ghost.piece, ghost.fits) else {
        return;
    };
    if *mode != ClickMode::PlaceOwn {
        return;
    }
    let [wood, refused, front] = drawn
        .looks
        .get_or_insert_with(|| {
            let look = |red, green, blue| StandardMaterial {
                base_color: Color::srgba(red, green, blue, ALPHA),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            };
            [
                materials.add(look(0.85, 0.65, 0.4)),
                materials.add(look(0.95, 0.15, 0.1)),
                materials.add(look(0.3, 0.2, 0.1)),
            ]
        })
        .clone();
    let look = if fits.is_ok() { wood } else { refused };
    let ground = (piece.cells())
        .map(|(x, y)| heights.height_of(x, y) * CELL_SIZE)
        .fold(f32::MIN, f32::max);
    let mut root = commands.spawn((
        Transform::from_translation(Vec3::Y * ground),
        Visibility::default(),
    ));
    root.with_children(|parent| {
        for ((low, high), look) in boxes(piece, heights.origin).into_iter().zip([look, front]) {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::from_corners(low, high))),
                MeshMaterial3d(look),
                Transform::from_translation((low + high) / 2.0),
                NotShadowCaster,
            ));
        }
    });
    let entity = root.id();
    commands.entity(*scene).add_child(entity);
    drawn.entity = Some(entity);
}
