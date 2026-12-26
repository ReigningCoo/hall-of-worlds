//! Soft pictures that always face the camera: what breath and its glow are
//! drawn with, so neither has an edge to it.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::view3d::ViewCamera;

/// How many pixels across each picture is.
const SIDE: u32 = 64;

/// What breath is drawn with, made once.
#[derive(Resource, Clone)]
pub(crate) struct Pictures {
    /// A square 2 across, facing `z`.
    pub(super) square: Handle<Mesh>,
    /// A light: brightest in its middle.
    pub(super) glow: Handle<Image>,
    /// A billow, uneven all over.
    pub(super) billow: Handle<Image>,
}

pub(crate) fn make_pictures(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.insert_resource(Pictures {
        square: meshes.add(Rectangle::new(2.0, 2.0)),
        glow: images.add(picture(|at| soft(at.length()))),
        billow: images.add(picture(billow)),
    });
}

/// Something always turned to the camera.
#[derive(Component)]
pub(crate) struct Sprite3d {
    /// Its middle, in the world.
    pub(super) at: Vec3,
    /// How far round it is turned as seen, in radians.
    pub(super) turn: f32,
    /// How far towards the camera it is drawn, of its size, so the ground or
    /// a neck it is in doesn't cut through it.
    pub(super) nearer: f32,
}

/// Turns every one to the camera.
pub(crate) fn face_camera(
    camera: Single<&GlobalTransform, With<ViewCamera>>,
    mut sprites: Query<(&Sprite3d, &mut Transform)>,
) {
    let facing = camera.rotation();
    for (sprite, mut transform) in &mut sprites {
        sprite.face(facing, &mut transform);
    }
}

impl Sprite3d {
    /// Turns `transform`, of its size already, to a camera `facing` this way.
    pub(super) fn face(&self, facing: Quat, transform: &mut Transform) {
        let nearer = facing * Vec3::Z * self.nearer * transform.scale.x;
        transform.translation = self.at + nearer;
        transform.rotation = facing * Quat::from_rotation_z(self.turn);
    }
}

/// How solid it is this far out of the way from its middle to its edge.
fn soft(out: f32) -> f32 {
    let left = 1.0 - out.min(1.0).powi(2);
    left * left
}

/// How solid a billow is at `at`, from -1 to 1 each way.
fn billow(at: Vec2) -> f32 {
    // Pushed about by a slow noise, then broken up by a finer one.
    let bent = at + (Vec2::new(noise(at * 2.0), noise(at * 2.0 + 17.0)) - 0.5) * 0.5;
    let fine = noise(bent * 3.0 + 5.0) * 0.6 + noise(bent * 7.0 + 31.0) * 0.4;
    let whole = soft(at.length()).min(1.0 - at.length().min(1.0));
    let uneven = soft(bent.length()) * (0.25 + 1.1 * fine);
    // Never past the picture's edge.
    uneven.min(whole * 3.0).clamp(0.0, 1.0)
}

/// A smooth noise from 0 to 1, about one bump a unit.
fn noise(at: Vec2) -> f32 {
    let (cell, share) = (at.floor(), at - at.floor());
    let share = share * share * (3.0 - 2.0 * share);
    let corner = |x: f32, y: f32| {
        let (x, y) = ((cell.x + x) as i32 as u32, (cell.y + y) as i32 as u32);
        let mixed = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263));
        let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
        ((mixed ^ (mixed >> 16)) & 0xffff) as f32 / 65_535.0
    };
    let top = corner(0.0, 0.0).lerp(corner(1.0, 0.0), share.x);
    let bottom = corner(0.0, 1.0).lerp(corner(1.0, 1.0), share.x);
    top.lerp(bottom, share.y)
}

/// A white picture, as solid at each place as `solid` says.
fn picture(solid: impl Fn(Vec2) -> f32) -> Image {
    let middle = (SIDE - 1) as f32 / 2.0;
    let pixels = (0..SIDE * SIDE)
        .flat_map(|n| {
            let place = Vec2::new((n % SIDE) as f32, (n / SIDE) as f32);
            let solid = solid((place - middle) / middle);
            [255, 255, 255, (solid * 255.0).round() as u8]
        })
        .collect();
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
mod tests;
