//! The glints' material (`assets/shaders/mica.wesl`): unlit, a faint golden
//! tile blended over the floor, never writing depth. Its one uniform changes only when Reduce
//! Motion does; the shader moves the glints by Bevy's own clock.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::common::Preferences;
use crate::dungeon_map::CELL_SIZE;

/// How much the golden tile under the flecks covers, on the Hall's way-in
/// tiles and the inn's way out alike: slight but there (owner, 2026-12-09:
/// more visible, a subtle golden background).
const GOLD: f32 = 0.16;

/// Order matches `struct Mica` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct MicaParams {
    /// `x`: 1 with Reduce Motion (no flashes in time, only by the view's
    /// angle), else 0; `y`: the golden tile's alpha; the rest unused.
    params: Vec4,
}

/// Flecks of mica on a faint golden tile.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct MicaMaterial {
    #[uniform(0)]
    params: MicaParams,
}

impl MicaMaterial {
    fn new(still: bool) -> Self {
        let mut material = Self {
            params: MicaParams {
                params: Vec4::new(0.0, GOLD, 0.0, 0.0),
            },
        };
        material.set_still(still);
        material
    }

    fn still(&self) -> bool {
        self.params.params.x != 0.0
    }

    fn set_still(&mut self, still: bool) {
        self.params.params.x = if still { 1.0 } else { 0.0 };
    }
}

impl Material for MicaMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/mica.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/mica.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

/// The one quad every glint lies on, and the one material they share. Made
/// the first time a glint is laid.
#[derive(Resource, Default)]
pub(super) struct MicaLooks(Option<Looks>);

#[derive(Clone)]
pub(super) struct Looks {
    pub(super) mesh: Handle<Mesh>,
    pub(super) material: Handle<MicaMaterial>,
}

impl MicaLooks {
    pub(super) fn get_or_make(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<MicaMaterial>,
        still: bool,
    ) -> Looks {
        self.0
            .get_or_insert_with(|| Looks {
                mesh: meshes.add(Rectangle::new(CELL_SIZE, CELL_SIZE)),
                material: materials.add(MicaMaterial::new(still)),
            })
            .clone()
    }
}

/// When Reduce Motion is turned on or off: the materials follow. Nothing is
/// written while it stays the same.
pub(super) fn follow_motion(
    preferences: Res<Preferences>,
    looks: Res<MicaLooks>,
    mut materials: ResMut<Assets<MicaMaterial>>,
) {
    if !preferences.is_changed() {
        return;
    }
    let Some(looks) = &looks.0 else {
        return;
    };
    let still = preferences.graphics.reduce_motion;
    let handle = &looks.material;
    if materials.get(handle).is_some_and(|m| m.still() != still)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.set_still(still);
    }
}
