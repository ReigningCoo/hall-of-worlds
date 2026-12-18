//! A distance field by jump flooding, in fragment passes: seeds mark every
//! filled scene pixel with its own place; each jump, half as long as the one
//! before, takes the nearest seed any of nine pixels that far away knows.
//! Rays then step through empty floor by the distance to the nearest seed.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

use super::SCENE_PIXELS;
use super::targets::Targets;

/// Jumps for the scene's size: 256, 128 ... 1 pixels.
pub(super) const JUMPS: usize = SCENE_PIXELS.trailing_zeros() as usize;

/// Which of the two jump pictures holds the finished field.
pub(super) const FINISHED: usize = JUMPS % 2;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct SeedMaterial {
    #[texture(0)]
    scene: Handle<Image>,
}

impl SeedMaterial {
    pub(super) fn new(targets: &Targets) -> Self {
        Self {
            scene: targets.scene.clone(),
        }
    }
}

impl Material2d for SeedMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/seed.wesl".into()
    }
}

/// Order matches `jump.wesl`; 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(super) struct JumpParams {
    step: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct JumpMaterial {
    #[uniform(0)]
    params: JumpParams,
    #[texture(1)]
    from: Handle<Image>,
}

impl JumpMaterial {
    /// The `jump`th pass, reading the picture the one before drew.
    pub(super) fn new(targets: &Targets, jump: usize) -> Self {
        Self {
            params: JumpParams {
                step: (SCENE_PIXELS >> (jump + 1)) as f32,
                ..default()
            },
            from: targets.jumps[jump % 2].clone(),
        }
    }
}

impl Material2d for JumpMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/jump.wesl".into()
    }
}
