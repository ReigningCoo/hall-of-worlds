//! The marble the panel is made of (`assets/shaders/marble_panel.wesl`), laid
//! over the panel's own plain stone colour, title and all.

use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::astrolabe::shape::STONE;
use crate::widgets::UiId;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct Marble {
    #[uniform(0)]
    stone: Vec4,
}

impl UiMaterial for Marble {
    fn fragment_shader() -> ShaderRef {
        "shaders/marble_panel.wesl".into()
    }
}

/// On the panel as it opens.
pub(super) fn lay(
    new: Query<(Entity, &UiId), Added<UiId>>,
    mut marbles: ResMut<Assets<Marble>>,
    mut commands: Commands,
) {
    let panel = (new.iter()).find(|(_, id)| id.parts() == ("astrolabe", "panel"));
    if let Some((entity, _)) = panel {
        let [red, green, blue] = STONE;
        let stone = LinearRgba::from(Color::srgb_u8(red, green, blue)).to_vec4();
        let marble = marbles.add(Marble { stone });
        commands.entity(entity).try_insert(MaterialNode(marble));
    }
}
