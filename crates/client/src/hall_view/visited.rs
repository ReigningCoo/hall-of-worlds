//! The World Gates the player has gone through, as the server tells them, and
//! the water in every gate's opening: orange for those, blue for the rest. Any
//! gate's water, in the Hall or on a planet, is a `GateWater`, given its
//! material here: a broken gate's own, with only some of its water there.

use bevy::prelude::*;
use shared::protocol::ServerMessage;
use std::collections::HashSet;

use super::GateModel;
use super::looks::BrokenLooks;
use super::water::{GateWaterMaterial, Sliding};
use crate::common::Preferences;
use crate::connection::FromServer;

/// The Hall gates (`GatePlace::number`) whose pairs the player has gone
/// through, either way.
#[derive(Resource, Default)]
pub struct VisitedGates(pub HashSet<u32>);

/// The sheet of water in a gate's opening: its material is put on here, and
/// changed when the player goes through or the gate breaks.
#[derive(Component, Clone, Copy)]
pub struct GateWater {
    /// The Hall gate it is, or leads to (`GatePlace::number`).
    pub place: u32,
    /// Whether it stands on a planet: broken, it sputters there, where in the
    /// Hall it is gone (owner).
    pub on_planet: bool,
}

/// The two waters, shared by every whole gate. Their pictures slide down while in
/// the Hall (`run_water`).
#[derive(Resource)]
pub(super) struct WaterMaterials {
    pub(super) blue: Handle<GateWaterMaterial>,
    pub(super) orange: Handle<GateWaterMaterial>,
}

impl FromWorld for WaterMaterials {
    fn from_world(world: &mut World) -> Self {
        let blue = GateModel::water_picture(false);
        let orange = GateModel::water_picture(true);
        let mut images = world.resource_mut::<Assets<Image>>();
        let (blue, orange) = (images.add(blue), images.add(orange));
        let mut materials = world.resource_mut::<Assets<GateWaterMaterial>>();
        let mut material = |picture| {
            materials.add(GateWaterMaterial {
                base: StandardMaterial {
                    base_color_texture: Some(picture),
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    cull_mode: None,
                    double_sided: true,
                    ..default()
                },
                extension: Sliding::default(),
            })
        };
        Self {
            blue: material(blue),
            orange: material(orange),
        }
    }
}

impl WaterMaterials {
    fn has(&self, material: &Handle<GateWaterMaterial>) -> bool {
        [&self.blue, &self.orange].contains(&material)
    }

    fn of(&self, place: u32, visited: &VisitedGates) -> Handle<GateWaterMaterial> {
        if visited.0.contains(&place) {
            self.orange.clone()
        } else {
            self.blue.clone()
        }
    }
}

/// Keeps what the server says of the gates gone through.
pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut visited: ResMut<VisitedGates>,
) {
    for message in from_server.read() {
        if let ServerMessage::VisitedGates(places) = &message.0 {
            visited.0 = places.iter().copied().collect();
        }
    }
}

/// Every frame: gives each gate's water its colour, and a broken gate's a
/// material of its own, changed only when how much of it is there sets off
/// somewhere or arrives. A dark gate's in the Hall is hidden.
pub(super) fn colour_water(
    (visited, looks): (Res<VisitedGates>, Res<BrokenLooks>),
    preferences: Res<Preferences>,
    shared: Res<WaterMaterials>,
    mut waters: Query<(
        Entity,
        &GateWater,
        &mut Visibility,
        Option<&mut MeshMaterial3d<GateWaterMaterial>>,
    )>,
    mut materials: ResMut<Assets<GateWaterMaterial>>,
    mut commands: Commands,
) {
    for (entity, water, mut shown, material) in &mut waters {
        let whole = shared.of(water.place, &visited);
        let fill = looks.get(water.place).map(|look| look.fill);
        let gone = !water.on_planet && fill.is_some_and(|fill| fill.stays_at(0.0));
        shown.set_if_neq(if gone {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        let Some(mut material) = material else {
            // Broken ones get their own next time.
            commands.entity(entity).insert(MeshMaterial3d(whole));
            continue;
        };
        let Some(fill) = fill.filter(|fill| !fill.stays_at(1.0)) else {
            if material.0 != whole {
                material.0 = whole;
            }
            continue;
        };
        let Some((base, running)) = materials
            .get(&whole)
            .map(|whole| (&whole.base, whole.extension.running()))
        else {
            continue;
        };
        let still = preferences.graphics.reduce_motion;
        let wanted = Sliding::broken(fill, running, water.on_planet, still);
        if shared.has(&material.0) {
            let base = base.clone();
            material.0 = materials.add(GateWaterMaterial {
                base,
                extension: wanted,
            });
            continue;
        }
        let picture = base.base_color_texture.clone();
        let stale = materials
            .get(&material.0)
            .is_some_and(|own| own.extension != wanted || own.base.base_color_texture != picture);
        if stale && let Some(mut own) = materials.get_mut(&material.0) {
            own.extension = wanted;
            own.base.base_color_texture = picture;
        }
    }
}

#[cfg(test)]
mod tests;
