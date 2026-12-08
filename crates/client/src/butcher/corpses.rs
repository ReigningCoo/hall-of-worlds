//! The corpses on the player's level, as the server tells them
//! (`ButcherNews::Corpses`: the whole list each time, those missing gone):
//! each a token with no base, clickable, named "Dead wolf", showing the
//! animal's model facing the way it fell (laid down by `lying.rs`).

use std::collections::HashMap;

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ButcherNews, CorpseLook, ServerMessage};

use crate::common::{
    Clickable, Facing, HoverName, MapPosition, ModelMaterial, SmoothPosition, Token,
};
use crate::connection::FromServer;
use crate::item_art::{CreatureModels, character_look_at};
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;

/// A corpse's token, by the dead animal's id.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Corpse(pub(super) Id);

/// Every corpse on the level: its token and how the server told it.
#[derive(Resource, Default)]
pub(super) struct Corpses(pub(super) HashMap<Id, (Entity, CorpseLook)>);

impl Corpses {
    /// A corpse told of, by id.
    pub(super) fn get(&self, id: Id) -> Option<&CorpseLook> {
        self.0.get(&id).map(|(_, look)| look)
    }
}

/// What a corpse is called when pointed at: "Dead wolf".
pub(super) fn dead_name(look: &CorpseLook) -> String {
    format!("Dead {}", look.kind.def().name.to_lowercase())
}

/// Keeps the corpses as told: new ones drawn, gone ones taken away, and
/// every one forgotten on another map (the server tells them again).
pub(super) fn read_corpses(
    mut from_server: MessageReader<FromServer>,
    mut corpses: ResMut<Corpses>,
    mut models: ResMut<CreatureModels>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ModelMaterial>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Butcher(ButcherNews::Corpses(told)) => {
                corpses.0.retain(|id, (entity, _)| {
                    let kept = told.iter().any(|look| look.id == *id);
                    if !kept {
                        commands.entity(*entity).despawn();
                    }
                    kept
                });
                for look in told {
                    if corpses.0.get(&look.id).is_some_and(|(_, was)| was == look) {
                        continue;
                    }
                    let entity = spawn(look, &mut commands);
                    let built = character_look_at(
                        look.kind,
                        look.gender,
                        look.stage,
                        &look.appearance,
                        &[],
                    );
                    let model = built.and_then(|built| {
                        models.model(&built, &mut meshes, &mut materials, &mut binds)
                    });
                    if let Some(model) = model {
                        commands.entity(entity).insert(model);
                    }
                    let old = corpses.0.insert(look.id, (entity, look.clone()));
                    if let Some((old, _)) = old {
                        commands.entity(old).despawn();
                    }
                }
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel(_)
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => {
                for (_, (entity, _)) in corpses.0.drain() {
                    commands.entity(entity).despawn();
                }
            }
            _ => {}
        }
    }
}

/// A corpse's token: where it lies, the way it fell, no base.
fn spawn(look: &CorpseLook, commands: &mut Commands) -> Entity {
    let (x, y) = look.at.cell();
    commands
        .spawn((
            Corpse(look.id),
            MapPosition { x, y },
            SmoothPosition::of_units((look.at.x, look.at.y)),
            Facing(look.heading),
            Token {
                base: look.kind.def().size,
                no_base: true,
                ..default()
            },
            Clickable,
            HoverName(dead_name(look)),
        ))
        .id()
}
