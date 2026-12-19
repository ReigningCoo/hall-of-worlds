//! A light's disc drawn soft at its edge (`disc.wesl`, radiance cascades
//! plan PR 6): each scene pixel glows by how much of it the disc covers, so a
//! light moving less than a pixel changes the light smoothly instead of
//! flickering as its disc jumps between pixels.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

/// Order matches `disc.wesl`; 32 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DiscParams {
    glow: Vec4,
    radius: f32,
    pixel: f32,
    /// 1 when light is kept in 8 bits (`packing.wesl`).
    packed: f32,
    spare: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub(super) struct DiscMaterial {
    #[uniform(0)]
    pub(super) params: DiscParams,
}

impl Material2d for DiscMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/disc.wesl".into()
    }
}

/// The square a disc is drawn on: its side, in world units, a scene pixel
/// wider than the disc all round.
pub(super) fn square_side(radius: f32, pixel: f32) -> f32 {
    2.0 * (radius + pixel)
}

impl DiscParams {
    /// A disc of `radius` glowing `glow` (linear), on its square, with scene
    /// pixels `pixel` wide (both in world units), squeezed into 8 bits when
    /// `packed`.
    pub(super) fn new(glow: Vec3, radius: f32, pixel: f32, packed: bool) -> Self {
        let side = square_side(radius, pixel);
        Self {
            glow: glow.extend(1.0),
            radius: radius / side,
            pixel: pixel / side,
            packed: if packed { 1.0 } else { 0.0 },
            ..default()
        }
    }
}
