//! What drawing is made of: models' parts, and waiting for shaders.

use bevy::prelude::*;
use bevy::render::MainWorld;
use bevy::render::render_resource::PipelineCache;

/// One piece of a model.
pub(super) struct Part {
    pub(super) mesh: Handle<Mesh>,
    pub(super) material: Handle<StandardMaterial>,
    pub(super) transform: Transform,
}

/// How many of the graphics card's programs are still being compiled. Anything
/// needing one isn't drawn until it is ready, which would leave a picture empty.
#[derive(Resource, Default)]
pub(super) struct StillCompiling(pub(super) usize);

/// Tells the main world, from the world that renders.
pub(super) fn count_compiling(mut main_world: ResMut<MainWorld>, cache: Res<PipelineCache>) {
    main_world.insert_resource(StillCompiling(cache.waiting_pipelines().count()));
}
