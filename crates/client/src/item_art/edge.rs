//! The lines of every picture (`assets/shaders/picture_edge.wesl`): drawn flat over a
//! page of pictures, it makes every pixel near enough to one of a model black, and puts
//! the model over it, with finer lines inside it where its shape or materials change.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// How thick lines are, in the page's pixels, and how many of those cross one unit of
/// a picture's own space. A page keeps a material for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Reach {
    pub(super) edge: u32,
    pub(super) line: u32,
    pub(super) unit: u32,
}

/// Order matches `struct Edge` in the shader. WebGL 2 refuses a uniform that
/// isn't a multiple of 16 bytes (the game quits on its first frame).
#[derive(ShaderType, Clone, Copy, Debug)]
struct EdgeParams {
    radius: f32,
    line: f32,
    pixels: f32,
    dark: f32,
    tune: Vec4,
}

/// Shows a page of models with their lines.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct EdgeMaterial {
    #[uniform(0)]
    params: EdgeParams,
    #[texture(1)]
    #[sampler(2)]
    models: Handle<Image>,
    /// The models' shapes (`shape.rs`).
    #[texture(3)]
    shapes: Handle<Image>,
}

impl EdgeMaterial {
    pub(super) fn new(
        reach: Reach,
        models: Handle<Image>,
        shapes: Handle<Image>,
        tune: &super::Tune,
    ) -> Self {
        Self {
            params: EdgeParams {
                radius: reach.edge as f32,
                line: reach.line as f32,
                pixels: reach.unit as f32,
                dark: tune.c.x,
                tune: Vec4::new(tune.c.z, tune.c.w, 0.0, 0.0),
            },
            models,
            shapes,
        }
    }
}

impl Material for EdgeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/picture_edge.wesl".into()
    }
}
