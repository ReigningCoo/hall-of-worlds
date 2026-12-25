//! The bodies on the player's level, as the server tells them
//! (`ButcherNews::Corpses`: the whole list each time, those missing gone,
//! vanishing): each a token not standing, clickable (but for a void
//! creature's, which holds nothing), named "Dead wolf",
//! showing the creature's model facing the way it fell (laid down by
//! `lying.rs`); one whose token was seen to fall is that token
//! (`fallen.rs`), dressed as it was.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ButcherNews, CorpseLook, ServerMessage};

use crate::common::{
    Clickable, Facing, Fallen, HoverName, MapPosition, ModelMaterial, SmoothPosition, Token,
    Vanishing, VoidSkin,
};
use crate::connection::FromServer;
use crate::item_art::{CreatureModels, character_look_at};
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;

/// A corpse's token, by the dead animal's id.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Corpse(pub(super) Id);

/// One still alive in a snare: it stands (`lying.rs` leaves it), until it is
/// told of dead.
#[derive(Component)]
pub(super) struct Snared;

/// Every corpse on the level: its token and how the server told it.
#[derive(Resource, Default)]
pub(super) struct Corpses(pub(super) HashMap<Id, (Entity, CorpseLook)>);

impl Corpses {
    /// A corpse told of, by id.
    pub(super) fn get(&self, id: Id) -> Option<&CorpseLook> {
        self.0.get(&id).map(|(_, look)| look)
    }
}

/// What a body is called when pointed at: "Dead wolf", "Dead goblin", or
/// "Snared hare" for one still alive in a snare.
pub(super) fn dead_name(look: &CorpseLook) -> String {
    let state = if look.alive { "Snared" } else { "Dead" };
    format!("{state} {}", look.kind.def().name.to_lowercase())
}

/// Whether two looks are the same body drawn the same, whatever it holds.
fn same_body(was: &CorpseLook, now: &CorpseLook) -> bool {
    let bare = |look: &CorpseLook| CorpseLook {
        loot: false,
        parts: false,
        ..look.clone()
    };
    bare(was) == bare(now)
}

/// What a model is built into.
type Assets3d<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<ModelMaterial>>,
    ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
);

/// Fallen tokens not yet bodies.
type Unclaimed<'w, 's> = Query<'w, 's, (Entity, &'static Fallen), Without<Corpse>>;

/// Keeps the corpses as told: new ones drawn, gone ones taken away, and
/// every one forgotten on another map (the server tells them again).
pub(super) fn read_corpses(
    mut from_server: MessageReader<FromServer>,
    mut corpses: ResMut<Corpses>,
    mut models: ResMut<CreatureModels>,
    (mut meshes, mut materials, mut binds): Assets3d,
    (time, fallen): (Res<Time>, Unclaimed),
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Butcher(ButcherNews::Corpses(told)) => {
                // Those gone vanish (`fallen::vanish` despawns them).
                corpses.0.retain(|id, (entity, look)| {
                    let kept = told.iter().any(|look| look.id == *id);
                    if !kept {
                        let going = Vanishing::body(now, look.void);
                        commands.entity(*entity).try_insert(going);
                    }
                    kept
                });
                for look in told {
                    // Only what it holds changed: the same body.
                    if let Some((_, was)) = corpses.0.get_mut(&look.id)
                        && same_body(was, look)
                    {
                        *was = look.clone();
                        continue;
                    }
                    // Its token has just fallen: that is the body.
                    if let Some((entity, _)) = fallen.iter().find(|(_, fell)| fell.id == look.id) {
                        super::fallen::keep_as_body(&mut commands, entity, look);
                        let old = corpses.0.insert(look.id, (entity, look.clone()));
                        if let Some((old, _)) = old.filter(|(old, _)| *old != entity) {
                            commands.entity(old).despawn();
                        }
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
                    if look.void {
                        commands.entity(entity).insert(VoidSkin);
                    }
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

/// A corpse's token: where it lies, the way it fell.
fn spawn(look: &CorpseLook, commands: &mut Commands) -> Entity {
    let (x, y) = look.at.cell();
    let mut body = commands.spawn((
        Corpse(look.id),
        MapPosition { x, y },
        SmoothPosition::of_units((look.at.x, look.at.y)),
        Facing(look.heading),
        Token {
            base: look.kind.def().size,
            ..default()
        },
        HoverName(dead_name(look)),
    ));
    if !look.void {
        body.insert(Clickable);
    }
    if look.alive {
        body.insert(Snared);
    }
    body.id()
}
