//! X-ray: what is hidden behind something else, drawn through it in one
//! colour (`assets/shaders/xray.wesl`), so tokens and things the player should
//! know about (bags) show through walls and hills (owner, 2026-11-09).
//!
//! An x-ray part is a copy of a model's mesh with this material. Its pipeline
//! turns the depth test round: a pixel is drawn only where something nearer
//! has already been drawn there. Every part is in the transparent pass, after
//! everything solid, sorted back to front with `order` breaking ties within
//! one model:
//!
//! 1. the picture (`PICTURE_ORDER`), a faint silhouette;
//! 2. the body (`FILL_ORDER`), its front faces as a faint fill, writing its
//!    depth so that what comes next is not drawn over it;
//! 3. the outline (`OUTLINE_ORDER`), the black outline's mesh seen from the
//!    front: it shows only round the body's fill, as a coloured outline.
//!
//! What isn't a creature (`white_fill`, `white_outline`: doors, stairs, bags)
//! is white, and dims with the light round the player (owner), so it doesn't
//! glare in the dark; `dungeon_map` hands it radiance's light (`set_light`).
//!
//! Where a model is in plain sight, its own front faces are exactly as far as
//! what is drawn, so nothing of it passes (with a little depth bias to be
//! sure); the outline's front faces are nearer than the body.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// How much of the colour shows on a hidden body, and on a hidden picture.
const FILL_ALPHA: f32 = 0.25;
const PICTURE_ALPHA: f32 = 0.45;

/// Sort order within one model (`Material::depth_bias`: nearer the camera
/// draws later). The picture stands above its token's middle, so it sorts
/// nearer than its token's body: it is moved back past it.
const PICTURE_ORDER: f32 = XRAY_FIRST - 40.0;
const FILL_ORDER: f32 = XRAY_FIRST;
const OUTLINE_ORDER: f32 = XRAY_FIRST + 0.01;

/// Every x-ray is drawn first of all that is see-through: before creatures' models
/// (`model`), which then cover the x-ray of what stands behind them, and before
/// see-through walls, memory and water. Only for sorting: this pipeline's own depth
/// bias is set apart, in `specialize`.
pub(super) const XRAY_FIRST: f32 = -20_000.0;

/// Sort order for what never counts as hiding anyone, though it may be in front
/// (grass round their feet): after every x-ray, before all else see-through.
pub const AFTER_XRAYS: f32 = XRAY_FIRST / 2.0;

/// The colour x-ray outlines are for anything that isn't a token.
const XRAY_WHITE: Color = Color::WHITE;

/// Order matches `struct Xray` in the shader. `lit`'s `x` is 1 while the
/// colour dims with the light round the player. 32 bytes, as WebGL 2 needs a
/// multiple of 16.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct XrayParams {
    colour: Vec4,
    lit: Vec4,
}

/// Radiance's place picture and light, as `common::ModelRadiance` has them.
#[derive(Clone, Debug, PartialEq)]
pub struct XrayLight {
    pub place: Handle<Image>,
    pub light: Handle<Image>,
}

/// Draws what is hidden behind something, in one colour.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(XrayKey)]
pub struct XrayMaterial {
    #[uniform(0)]
    params: XrayParams,
    /// A picture whose alpha cuts the shape out (an icon's), or none.
    #[texture(1)]
    #[sampler(2)]
    picture: Option<Handle<Image>>,
    /// Where radiance's light lies and where the player is (`dungeon_map`'s
    /// `ModelPlace`), and the light, while it dims with it.
    #[texture(3, sample_type = "float", filterable = false)]
    place: Option<Handle<Image>>,
    #[texture(4, sample_type = "float", filterable = false)]
    light: Option<Handle<Image>>,
    order: f32,
    writes_depth: bool,
    /// Whether it dims with the light round the player at all.
    dims: bool,
}

/// What the pipeline differs by.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct XrayKey {
    writes_depth: bool,
}

impl From<&XrayMaterial> for XrayKey {
    fn from(material: &XrayMaterial) -> Self {
        Self {
            writes_depth: material.writes_depth,
        }
    }
}

impl XrayMaterial {
    /// A hidden model's outline, in `colour`: for its outline mesh.
    pub fn outline(colour: Color) -> Self {
        Self::new(colour, 1.0, None, OUTLINE_ORDER, false)
    }

    /// A hidden model's body, faintly in `colour`: for its own mesh.
    pub fn fill(colour: Color) -> Self {
        Self::new(colour, FILL_ALPHA, None, FILL_ORDER, true)
    }

    /// A hidden thing's outline that isn't a creature's: white, dimming with
    /// the light round the player.
    pub fn white_outline() -> Self {
        Self {
            dims: true,
            ..Self::outline(XRAY_WHITE)
        }
    }

    /// Its body, faintly, the same.
    pub fn white_fill() -> Self {
        Self {
            dims: true,
            ..Self::fill(XRAY_WHITE)
        }
    }

    /// Whether `set_light` would change it.
    pub fn wants_light(&self, light: Option<&XrayLight>) -> bool {
        let now = self.place.as_ref().zip(self.light.as_ref());
        self.dims && now != light.map(|given| (&given.place, &given.light))
    }

    /// Dims it with the light round the player, or shows it whole (`None`:
    /// the Hall of Worlds). Nothing for one that never dims.
    pub fn set_light(&mut self, light: Option<&XrayLight>) {
        if !self.dims {
            return;
        }
        self.params.lit.x = if light.is_some() { 1.0 } else { 0.0 };
        self.place = light.map(|given| given.place.clone());
        self.light = light.map(|given| given.light.clone());
    }

    /// Whether it dims with the light round the player.
    pub fn dims(&self) -> bool {
        self.dims
    }

    /// A hidden picture's silhouette in `colour`, cut out by `picture`.
    pub fn picture(colour: Color, picture: Handle<Image>) -> Self {
        Self::new(colour, PICTURE_ALPHA, Some(picture), PICTURE_ORDER, false)
    }

    fn new(
        colour: Color,
        alpha: f32,
        picture: Option<Handle<Image>>,
        order: f32,
        writes_depth: bool,
    ) -> Self {
        Self {
            params: XrayParams {
                colour: colour.with_alpha(alpha).to_linear().to_vec4(),
                lit: Vec4::ZERO,
            },
            picture,
            place: None,
            light: None,
            order,
            writes_depth,
            dims: false,
        }
    }
}

impl Material for XrayMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/xray.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        self.order
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            // Depth is reversed (1 is nearest): only what is further than what
            // is already drawn passes.
            depth.depth_compare = Some(CompareFunction::Less);
            depth.depth_write_enabled = Some(key.bind_group_data.writes_depth);
            // Nearer by a hair, so a model's faces in plain sight never pass.
            depth.bias.constant = 8;
            depth.bias.slope_scale = 1.0;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
