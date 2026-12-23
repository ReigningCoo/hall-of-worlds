//! The surface material's uniform: everything the sight mask shader is told
//! beside its pictures.

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

/// Order matches `struct Mask` in the shader. WebGL 2 refuses a uniform that
/// isn't a multiple of 16 bytes (the game quits on entering a site): it is
/// 304.
#[derive(ShaderType, Reflect, Clone, Copy, Debug, Default)]
pub(in crate::dungeon_map::sight_lines) struct MaskParams {
    /// The corner of the mask with the smallest world `x` and `z`.
    pub(super) origin: Vec2,
    /// One over the world size it covers.
    pub(super) per_unit: Vec2,
    pub(super) side: f32,
    /// 1 when a liquid moves (along `mesh::flow` where it slopes), by the
    /// shader's own clock (Bevy's globals), so the material never changes
    /// each frame; 0 on every material but the lit liquids', and with Reduce
    /// Motion.
    pub(super) flowing: f32,
    /// The cosine of half the wedge's angle (see `Wedge`).
    pub(super) wedge_cos: f32,
    /// 1 when the wedge hides what is in it, 0 off.
    pub(super) wedge_on: f32,
    /// The wedge's point, in world `x` and `z`.
    pub(super) wedge_at: Vec2,
    /// Which way the wedge opens, in world `x` and `z`, of length 1.
    pub(super) wedge_towards: Vec2,
    /// World units one repeat of the picture covers, its coordinates taken
    /// from where the surface is; 0 keeps the mesh's own.
    pub(super) repeat: f32,
    /// 1 for memory: the picture in sepia.
    pub(super) sepia: f32,
    /// 1 with Floor Textures off: a picture with mipmaps as its average colour.
    pub(super) plain: f32,
    /// 1 when `relief` holds the picture's normal map.
    pub(super) relief: f32,
    /// The outside ground (`outdoor_ground`): the cell `ground_map`'s first
    /// texel is for, and how many cells it has across and down (0: not the
    /// ground, or not ready).
    pub(super) ground_origin: Vec2,
    pub(super) ground_size: Vec2,
    /// Where the level's drawing origin (`common::DrawOrigin`) is, in world
    /// units on the level's own count: added back to a surface's place for
    /// what must stay where it is when the origin moves (pictures, the
    /// ground's borders, liquids). Whole units, exact in an `f32`.
    pub(super) world_shift: Vec2,
    /// Heat haze (`haze.wesl`): how far, in world units, what is behind it
    /// is bent at most; 0 for every other surface.
    pub(super) haze: f32,
    /// How the surface takes radiance cascades' light (`radiance::Takes`):
    /// 0 not at all, 1 every face, 2 upright faces only.
    pub(super) radiance: f32,
    /// Mip levels of the base picture and of `ground_layers` (0: not known
    /// yet), as WebGL 2 can't ask a texture for them.
    pub(super) levels: Vec2,
    /// World units one repeat of each of `ground_layers`' textures covers, by
    /// layer, four to a vector (0: not loaded yet).
    pub(super) ground_repeat: [Vec4; 4],
    /// A liquid's look (`liquid::LiquidLook::uniforms`), drawn by
    /// `liquid.wesl` instead of a picture; all 0 for every other surface.
    pub(super) liquid: [Vec4; 3],
    /// Cascade 0's tile of directions, gain and least light (`rays`).
    pub(super) rays_read: Vec4,
    /// The sky's light on open ground now (`set_sky`); `w` 1 when radiance's
    /// light is kept in 8 bits (`set_light`).
    pub(super) sky: Vec4,
    /// Where radiance's light lies (`radiance_floors::ProbeGrid`, its own
    /// area, snapped to the probes): corner `xy`, one over its size `zw`.
    pub(super) radiance_place: Vec4,
    /// Grass blades (`grass::GrassThinning`): `x` 1 for grass's vertex
    /// stage, then where thinning with the camera's distance begins and
    /// ends and the share left at its end; all 0 for every other surface.
    pub(super) grass: Vec4,
    /// What the sun's or a moon's shadow takes from the sky's light (`rgb`,
    /// `set_sun_shade`); 0: no shadows.
    pub(super) sun_shade: Vec4,
}

impl MaskParams {
    /// Maps the surface onto the mask over `min` to `min + size` (world `x`
    /// and `z`), with the drawing origin `shift` from the level's own count.
    pub(in crate::dungeon_map::sight_lines) fn place(
        &mut self,
        min: Vec2,
        size: Vec2,
        shift: Vec2,
    ) {
        self.origin = min;
        self.per_unit = size.recip();
        self.world_shift = shift;
    }
}
