//! The glints' material (`assets/shaders/mica.wesl`): unlit, blended over the
//! floor, never writing depth. Its one uniform changes only when Reduce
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

/// How much of the Hall's way-in tile a faint pane of glass covers: barely
/// there (blended in linear colour, so over the Hall's black even 0.03 showed
/// as a grey square, and 0.006 still as a dark one). The inn's door has none.
const GLASS: f32 = 0.002;

/// Order matches `struct Mica` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct MicaParams {
    /// `x`: 1 with Reduce Motion (no flashes in time, only by the view's
    /// angle), else 0; `y`: the glass's alpha; the rest unused.
    params: Vec4,
}

/// Flecks of mica, perhaps in a faint pane of glass.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct MicaMaterial {
    #[uniform(0)]
    params: MicaParams,
}

impl MicaMaterial {
    fn new(glass: f32, still: bool) -> Self {
        let mut material = Self {
            params: MicaParams {
                params: Vec4::new(0.0, glass, 0.0, 0.0),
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

/// The one quad every glint lies on, and the two materials: the Hall's, with
/// its glass, and the door's. Made the first time a glint is laid.
#[derive(Resource, Default)]
pub(super) struct MicaLooks(Option<Looks>);

#[derive(Clone)]
pub(super) struct Looks {
    pub(super) mesh: Handle<Mesh>,
    pub(super) hall: Handle<MicaMaterial>,
    pub(super) door: Handle<MicaMaterial>,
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
                hall: materials.add(MicaMaterial::new(GLASS, still)),
                door: materials.add(MicaMaterial::new(0.0, still)),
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
    for handle in [&looks.hall, &looks.door] {
        if materials.get(handle).is_some_and(|m| m.still() != still)
            && let Some(mut material) = materials.get_mut(handle)
        {
            material.set_still(still);
        }
    }
}
