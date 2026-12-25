//! The crystal on the panel (`assets/shaders/crystal_panel.wesl`): what the
//! foyer's shows, looked straight into, with the ring's glow round it.

use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::state::Panel;
use crate::astrolabe::crystal::CrystalParams;
use crate::astrolabe::look::CrystalLook;
use crate::astrolabe::planet::Planet;
use crate::common::Preferences;
use crate::dom::Round;
use crate::widgets::UiId;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default, PartialEq)]
pub(super) struct PanelCrystal {
    #[uniform(0)]
    params: CrystalParams,
    #[texture(1)]
    #[sampler(2)]
    planet: Option<Handle<Image>>,
}

impl UiMaterial for PanelCrystal {
    fn fragment_shader() -> ShaderRef {
        "shaders/crystal_panel.wesl".into()
    }
}

/// Into its button as the panel opens.
pub(super) fn set(
    new: Query<(Entity, &UiId), Added<UiId>>,
    mut crystals: ResMut<Assets<PanelCrystal>>,
    mut commands: Commands,
) {
    let window = (new.iter()).find(|(_, id)| id.parts() == ("astrolabe", "window"));
    if let Some((entity, _)) = window {
        let filling = Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        };
        let crystal = MaterialNode(crystals.add(PanelCrystal::default()));
        commands
            .entity(entity)
            .try_insert(Round)
            .with_child((crystal, filling));
    }
}

/// While the panel is open, written only when it differs.
pub(super) fn follow(
    panel: Res<Panel>,
    (look, planet): (Res<CrystalLook>, Res<Planet>),
    preferences: Res<Preferences>,
    shown: Query<&MaterialNode<PanelCrystal>>,
    mut crystals: ResMut<Assets<PanelCrystal>>,
) {
    if panel.0.is_none() {
        return;
    }
    let picture = planet.picture();
    let still = preferences.graphics.reduce_motion;
    let wanted = PanelCrystal {
        params: CrystalParams::new(&look, picture.is_some(), still),
        planet: picture,
    };
    for node in &shown {
        if crystals.get(&node.0).is_some_and(|now| *now != wanted)
            && let Some(mut crystal) = crystals.get_mut(&node.0)
        {
            *crystal = wanted.clone();
        }
    }
}
