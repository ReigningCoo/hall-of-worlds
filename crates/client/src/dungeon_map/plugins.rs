//! The dungeon view's own parts with plugins of their own, added from
//! `DungeonMapPlugin` (kept here so `mod.rs` stays small).

use bevy::prelude::*;

use super::{
    blood, dressed, face_point, fog, grass, ground_shade, herbs, liquid, lit_as_ground,
    outdoor_ground, puddles, rain, remembered_models, spell_fx, sun_shadows, town, traps, wind,
};

/// Adds them.
pub(super) fn add(app: &mut App) {
    app.add_message::<herbs::PickPlant>()
        .add_plugins((
            MaterialPlugin::<rain::RainMaterial>::default(),
            fog::FogPlugin,
        ))
        .add_plugins((puddles::PuddlesPlugin, outdoor_ground::OutdoorGroundPlugin))
        .add_plugins((dressed::DressedPlugin, liquid::CrustPlugin, town::Sails))
        .add_plugins((blood::BloodPlugin, lit_as_ground::LitAsGroundPlugin))
        .add_plugins((traps::TrapMapPlugin, face_point::Fab))
        .add_plugins((
            spell_fx::SpellFxPlugin,
            remembered_models::RememberedModelsPlugin,
        ))
        .add_plugins((
            grass::GrassPlugin,
            wind::WindPlugin,
            ground_shade::GroundShadePlugin,
            sun_shadows::SunShadowsPlugin,
        ));
}
