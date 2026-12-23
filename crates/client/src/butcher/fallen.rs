//! Tokens of those who have just died (`common::Fallen`, let go by
//! `entities`): each kept as the body the server tells of with the same id,
//! collapsing from when it died (`lying.rs`); one the server tells of no
//! body for vanishes once it has lain a moment. Bodies going away vanish
//! (`common::Vanishing`) rather than disappearing.

use bevy::prelude::*;
use shared::protocol::{CorpseLook, ServerMessage};

use super::corpses::{Corpse, Corpses, dead_name};
use crate::common::{
    Clickable, Facing, Fallen, HoverName, MapPosition, SmoothPosition, Vanishing, VoidSkin,
};
use crate::connection::FromServer;

/// How long a fallen token lies waiting to be told of as a body, in
/// seconds, before it vanishes: someone who left nothing.
const UNCLAIMED_SECONDS: f32 = 3.0;

/// Makes this fallen token the body told as `look`: clickable (but for a void
/// creature's, which holds nothing), named, where the server has it.
pub(super) fn keep_as_body(commands: &mut Commands, entity: Entity, look: &CorpseLook) {
    let (x, y) = look.at.cell();
    commands.entity(entity).insert((
        Corpse(look.id),
        MapPosition { x, y },
        SmoothPosition::of_units((look.at.x, look.at.y)),
        Facing(look.heading),
        HoverName(dead_name(look)),
    ));
    if !look.void {
        commands.entity(entity).insert(Clickable);
    }
}

/// Fallen tokens neither bodies yet nor vanishing.
type Unbodied<'w, 's> =
    Query<'w, 's, (Entity, &'static Fallen, Has<VoidSkin>), (Without<Corpse>, Without<Vanishing>)>;

/// Bodies and fallen tokens vanishing.
type Going<'w, 's> = Query<'w, 's, (Entity, &'static Vanishing), Or<(With<Corpse>, With<Fallen>)>>;

/// Fallen tokens not yet bodies: kept as the body told of with their id
/// (taking the place of one drawn before the token fell), or vanishing
/// once they have lain `UNCLAIMED_SECONDS` with none.
pub(super) fn keep_fallen(
    time: Res<Time>,
    mut corpses: ResMut<Corpses>,
    fallen: Unbodied<'_, '_>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    for (entity, fell, void) in &fallen {
        if let Some((drawn, look)) = corpses.0.get_mut(&fell.id) {
            if *drawn != entity {
                commands.entity(*drawn).despawn();
                *drawn = entity;
            }
            keep_as_body(&mut commands, entity, look);
        } else if now - fell.since > UNCLAIMED_SECONDS {
            commands.entity(entity).insert(Vanishing::body(now, void));
        }
    }
}

/// Bodies (and fallen tokens) that have finished vanishing go; another map
/// forgets every fallen one not yet a body (`read_corpses` forgets those).
pub(super) fn vanish(
    time: Res<Time>,
    mut from_server: MessageReader<FromServer>,
    going: Going<'_, '_>,
    fallen: Query<Entity, (With<Fallen>, Without<Corpse>)>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    for (entity, vanishing) in &going {
        if vanishing.left(now).is_none() {
            commands.entity(entity).despawn();
        }
    }
    let elsewhere = from_server.read().any(|FromServer(message)| {
        matches!(
            message,
            ServerMessage::Welcome { .. }
                | ServerMessage::EnterLevel(_)
                | ServerMessage::EnterHall { .. }
                | ServerMessage::OnWorldMap { .. }
        )
    });
    if elsewhere {
        for entity in &fallen {
            commands.entity(entity).despawn();
        }
    }
}
