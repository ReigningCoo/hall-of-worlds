//! Surfaces' material: the standard one, with the sight mask added.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::super::liquid::LiquidLook;
use super::Wedge;

mod grass;
mod like;
mod params;
mod radiance;
mod sway;

pub use grass::{ATTRIBUTE_GRASS_ROOT, GrassThinning, load_grass_vertex};

use params::MaskParams;
pub use radiance::Takes;
use sway::SwayParams;
pub use sway::{MOST_PARTING, Wind, load_tree_vertex};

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

/// What makes a surface's pipeline differ: heat haze writes no depth, so
/// what is blended behind it still draws (unbent) rather than vanishing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SightMaskKey {
    haze: bool,
    /// Grass blades take their own vertex stage (`grass.wesl`).
    grass: bool,
    /// Trees swaying take theirs (`tree_sway.wesl`).
    tree: bool,
}

impl From<&SightMask> for SightMaskKey {
    fn from(mask: &SightMask) -> Self {
        Self {
            haze: mask.params.haze > 0.0,
            grass: mask.params.grass.x > 0.5,
            tree: mask.tree_sways(),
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
    /// Cascade 0's atlas, for upright faces' light by direction.
    #[texture(109)]
    rays: Option<Handle<Image>>,
    /// The wind and the creatures grass parts round (`sway.rs`).
    #[uniform(110)]
    sway: SwayParams,
}

impl MaterialExtension for SightMask {
    fn fragment_shader() -> ShaderRef {
        "shaders/sight_mask.wesl".into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.haze
            && let Some(depth) = descriptor.depth_stencil.as_mut()
        {
            depth.depth_write_enabled = Some(false);
        }
        if key.bind_group_data.grass
            && let Some(shader) = grass::grass_vertex()
        {
            descriptor.vertex.shader = shader;
            descriptor.vertex.buffers = vec![grass::blade_layout(layout)?];
            grass::draw_solid(descriptor);
        }
        if key.bind_group_data.tree
            && let Some(shader) = sway::tree_vertex()
        {
            descriptor.vertex.shader = shader;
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
    /// repeating every so many world units (`GroundKind::repeat`), with
    /// `levels` mip levels.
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
            rays: None,
            sway: SwayParams::default(),
        }
    }
}
