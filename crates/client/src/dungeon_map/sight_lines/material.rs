//! Surfaces' material: the standard one, with the sight mask added.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::super::liquid::LiquidLook;
use super::Wedge;

/// A surface's material: the standard one, shown only inside or only outside
/// what the mask says is in sight.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SightMask>;

/// Which part of a surface to show. Values match `sight_mask.wesl`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaskSide {
    InSight,
    OutOfSight,
}

impl MaskSide {
    fn value(self) -> f32 {
        match self {
            Self::InSight => 1.0,
            Self::OutOfSight => -1.0,
        }
    }
}

/// Order matches `struct Mask` in the shader. WebGL 2 refuses a uniform that
/// isn't a multiple of 16 bytes (the game quits on entering a site): it is
/// 224.
#[derive(ShaderType, Reflect, Clone, Copy, Debug, Default)]
pub struct MaskParams {
    /// The corner of the mask with the smallest world `x` and `z`.
    pub(super) origin: Vec2,
    /// One over the world size it covers.
    pub(super) per_unit: Vec2,
    side: f32,
    /// 1 when a liquid moves (along `mesh::flow` where it slopes), by the
    /// shader's own clock (Bevy's globals), so the material never changes
    /// each frame; 0 on every material but the lit liquids', and with Reduce
    /// Motion.
    flowing: f32,
    /// The cosine of half the wedge's angle (see `Wedge`).
    wedge_cos: f32,
    /// 1 when the wedge hides what is in it, 0 off.
    wedge_on: f32,
    /// The wedge's point, in world `x` and `z`.
    wedge_at: Vec2,
    /// Which way the wedge opens, in world `x` and `z`, of length 1.
    wedge_towards: Vec2,
    /// World units one repeat of the picture covers, its coordinates taken
    /// from where the surface is; 0 keeps the mesh's own.
    repeat: f32,
    /// 1 for memory: the picture in sepia.
    sepia: f32,
    /// 1 with Floor Textures off: a picture with mipmaps as its average colour.
    plain: f32,
    /// 1 when `relief` holds the picture's normal map.
    relief: f32,
    /// The outside ground (`outdoor_ground`): the cell `ground_map`'s first
    /// texel is for, and how many cells it has across and down (0: not the
    /// ground, or not ready).
    ground_origin: Vec2,
    ground_size: Vec2,
    /// Where the level's drawing origin (`common::DrawOrigin`) is, in world
    /// units on the level's own count: added back to a surface's place for
    /// what must stay where it is when the origin moves (pictures, the
    /// ground's borders, liquids). Whole units, exact in an `f32`.
    pub(super) world_shift: Vec2,
    /// Heat haze (`haze.wesl`): how far, in world units, what is behind it
    /// is bent at most; 0 for every other surface.
    haze: f32,
    /// 1 when the floor takes its light from `light` (radiance cascades) in
    /// place of the vertex colours' cell light.
    radiance: f32,
    /// Mip levels of the base picture and of `ground_layers` (0: not known
    /// yet), as WebGL 2 can't ask a texture for them.
    levels: Vec2,
    /// World units one repeat of each of `ground_layers`' textures covers, by
    /// layer, four to a vector (0: not loaded yet).
    ground_repeat: [Vec4; 4],
    /// A liquid's look (`liquid::LiquidLook::uniforms`), drawn by
    /// `liquid.wesl` instead of a picture; all 0 for every other surface.
    liquid: [Vec4; 3],
}

/// What makes a surface's pipeline differ: heat haze writes no depth, so
/// what is blended behind it still draws (unbent) rather than vanishing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SightMaskKey {
    haze: bool,
}

impl From<&SightMask> for SightMaskKey {
    fn from(mask: &SightMask) -> Self {
        Self {
            haze: mask.params.haze > 0.0,
        }
    }
}

/// Adds the mask to a surface's standard material.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(SightMaskKey)]
pub struct SightMask {
    #[uniform(100)]
    pub(super) params: MaskParams,
    #[texture(101)]
    #[sampler(102)]
    mask: Handle<Image>,
    /// The picture's normal map, if it has one (`params.relief`).
    #[texture(103)]
    #[sampler(104)]
    relief: Option<Handle<Image>>,
    /// The outside ground's textures in one array: each kind's colours, then
    /// each one's normal map (`outdoor_ground::layers`).
    #[texture(105, dimension = "2d_array")]
    #[sampler(106)]
    ground_layers: Option<Handle<Image>>,
    /// Each cell's ground kind, as its layer (`outdoor_ground::map`).
    #[texture(107)]
    ground_map: Option<Handle<Image>>,
    /// Radiance cascades' light over the mask's area (`common::RadianceLight`).
    #[texture(108)]
    light: Option<Handle<Image>>,
}

impl MaterialExtension for SightMask {
    fn fragment_shader() -> ShaderRef {
        "shaders/sight_mask.wesl".into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.haze
            && let Some(depth) = descriptor.depth_stencil.as_mut()
        {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

impl SightMask {
    /// Shows the whole surface (`None`, for the Hall of Worlds, where nothing
    /// blocks sight and the mask would cut off the far end), or only one side
    /// of the mask's edge again.
    pub fn set_side(&mut self, side: Option<MaskSide>) {
        let value = side.map_or(0.0, MaskSide::value);
        if self.params.side != value {
            self.params.side = value;
        }
    }

    /// Hides what is inside `wedge`, or nothing (`None`).
    pub fn set_wedge(&mut self, wedge: Option<Wedge>) {
        let params = &mut self.params;
        match wedge {
            Some(wedge) => {
                params.wedge_on = 1.0;
                params.wedge_at = wedge.at;
                params.wedge_towards = wedge.towards;
                params.wedge_cos = (wedge.degrees.to_radians() / 2.0).cos();
            }
            None => params.wedge_on = 0.0,
        }
    }

    /// Takes `other`'s wedge (or none), as it is.
    pub fn wedge_like(&mut self, other: &SightMask) {
        let (params, from) = (&mut self.params, &other.params);
        params.wedge_on = from.wedge_on;
        params.wedge_at = from.wedge_at;
        params.wedge_towards = from.wedge_towards;
        params.wedge_cos = from.wedge_cos;
    }

    /// Whether the liquid moves (by the shader's own clock).
    pub fn flowing(&self) -> bool {
        self.params.flowing > 0.5
    }

    /// Whether the liquid moves.
    pub fn set_flowing(&mut self, flowing: bool) {
        self.params.flowing = if flowing { 1.0 } else { 0.0 };
    }

    /// Takes picture coordinates from where the surface is, a repeat every
    /// `repeat` world units (0: the mesh's own), shaded by `relief`'s normal
    /// map if there is one.
    pub fn set_picture(&mut self, repeat: f32, relief: Option<Handle<Image>>) {
        self.params.repeat = repeat;
        self.params.relief = if relief.is_some() { 1.0 } else { 0.0 };
        self.relief = relief;
    }

    /// Lights the surface from radiance cascades' `light`, or by the vertex
    /// colours again (`None`).
    pub fn set_light(&mut self, light: Option<Handle<Image>>) {
        self.params.radiance = if light.is_some() { 1.0 } else { 0.0 };
        self.light = light;
    }

    /// Draws the surface as the liquid `look`, with no picture.
    pub fn set_liquid(&mut self, look: &LiquidLook) {
        self.params.liquid = look.uniforms();
    }

    /// A liquid's detail (`LiquidLook::detail`): lava's crust share.
    pub fn detail(&self) -> f32 {
        self.params.liquid[2].w
    }

    /// Changes a liquid's detail alone: lava's crust by the weather.
    pub fn set_detail(&mut self, detail: f32) {
        self.params.liquid[2].w = detail;
    }

    /// Draws the surface as heat haze bending what is behind it by up to
    /// `bend` world units (its base material must be transmissive).
    pub fn set_haze(&mut self, bend: f32) {
        self.params.haze = bend;
    }

    /// Whether the picture is drawn in memory's sepia.
    pub fn set_sepia(&mut self, sepia: bool) {
        self.params.sepia = if sepia { 1.0 } else { 0.0 };
    }

    /// Whether the picture, if it has mipmaps, is drawn as its average colour.
    pub fn plain(&self) -> bool {
        self.params.plain > 0.5
    }

    /// The base picture's mip levels, as the shader is told them.
    pub fn base_levels(&self) -> u32 {
        self.params.levels.x as u32
    }

    pub fn set_base_levels(&mut self, levels: u32) {
        self.params.levels.x = levels as f32;
    }

    pub fn set_plain(&mut self, plain: bool) {
        self.params.plain = if plain { 1.0 } else { 0.0 };
    }

    /// Draws the surface as the outside ground from `layers`, each layer
    /// repeating every so many world units, with `levels` mip levels.
    pub fn set_ground_layers(&mut self, layers: Handle<Image>, repeats: [f32; 16], levels: u32) {
        self.params.levels.y = levels as f32;
        for (vector, four) in self.params.ground_repeat.iter_mut().zip(repeats.chunks(4)) {
            *vector = Vec4::from_slice(four);
        }
        self.ground_layers = Some(layers);
    }

    pub fn has_ground_layers(&self) -> bool {
        self.ground_layers.is_some()
    }

    /// Each cell's ground, from the cell `origin`, `size` cells across and
    /// down.
    pub fn set_ground_map(&mut self, map: Handle<Image>, origin: IVec2, size: UVec2) {
        self.params.ground_origin = origin.as_vec2();
        self.params.ground_size = size.as_vec2();
        self.ground_map = Some(map);
    }

    pub fn new(mask: Handle<Image>, side: MaskSide) -> Self {
        Self {
            params: MaskParams {
                per_unit: Vec2::ONE,
                side: side.value(),
                ..default()
            },
            mask,
            relief: None,
            ground_layers: None,
            ground_map: None,
            light: None,
        }
    }
}
