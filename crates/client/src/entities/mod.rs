//! Others on the map: mobs and other players, as tokens, for as long as the server
//! says they can be seen. See `docs/context/client/entities.md`.

mod boss_look;
mod companion;
mod dressed;
mod fab;
mod facing;
mod fall;
mod flash;
mod health_bars;
mod hover_name;
mod last_fight;
mod marked;
mod morph;
mod moving;
mod names;
mod pictures;
mod seen;
mod wind_up_bars;

use pictures::{picture, picture_size};

use std::collections::HashMap;

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::sheet::Feeling;

use crate::common::{Attitude, DetectMonsters, Icon, Token};
use crate::connection::{FromServer, ToServer};
use crate::inventory::Carried;
use crate::player::{Player, PlayerSystems};

use moving::show_moving;

pub struct EntitiesPlugin;

impl Plugin for EntitiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<health_bars::BossEdgeMaterial>::default())
            .init_resource::<Others>()
            .init_resource::<health_bars::SeenHealth>()
            .init_resource::<last_fight::LastFight>()
            .init_resource::<wind_up_bars::SeenWindUps>()
            .add_systems(Startup, health_bars::make_boss_edges)
            .add_systems(
                PostUpdate,
                (
                    health_bars::take_health,
                    last_fight::note_fights,
                    health_bars::show_health_bars,
                    wind_up_bars::take_wind_ups,
                    wind_up_bars::show_wind_up_bars,
                    names::show_names,
                )
                    .chain()
                    // Placed before the interface's layout, or they show a frame late.
                    .after(TransformSystems::Propagate)
                    .before(bevy::ui::UiSystems::Layout),
            )
            .add_systems(
                Update,
                (
                    (
                        read_server,
                        show_moving,
                        show_own_kind,
                        dressed::show_own_dress,
                        morph::play_morphs,
                    )
                        .chain()
                        .after(PlayerSystems::Travel),
                    flash::flash_harmed.after(read_server),
                    facing::read_turns.after(read_server),
                    boss_look::show_bosses.after(read_server),
                    fab::find_creatures.in_set(crate::common::FabSystems::Find),
                ),
            );
    }
}

/// A token's attitude, from how what it stands for feels about the player.
fn attitude(feeling: Feeling) -> Attitude {
    match feeling {
        Feeling::None => Attitude::None,
        Feeling::Friendly => Attitude::Friendly,
        Feeling::Neutral => Attitude::Neutral,
        Feeling::Unfriendly => Attitude::Unfriendly,
    }
}

/// Others on the map, by their ids.
#[derive(Resource, Default)]
struct Others(HashMap<Id, Entity>);

#[allow(clippy::too_many_arguments)]
fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut others: ResMut<Others>,
    mut on_level: Local<bool>,
    mut seeing: seen::Seeing,
    time: Res<Time>,
    detect: Res<DetectMonsters>,
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::EntitySeen(look) => {
                let now = time.elapsed_secs_f64();
                seeing.seen(&mut commands, &mut others, *on_level, look, now);
            }
            ServerMessage::Moves(stretches) => {
                for stretch in stretches {
                    seeing.moved(&mut commands, &others, *on_level, stretch);
                }
            }
            ServerMessage::Sneaking(Some(id), on) => {
                if let Some(&entity) = others.0.get(id) {
                    match on {
                        true => commands.entity(entity).insert(crate::common::Sneaks),
                        false => commands.entity(entity).remove::<crate::common::Sneaks>(),
                    };
                }
            }
            ServerMessage::Flight(id, flight) => {
                if let Some(&entity) = others.0.get(id) {
                    match flight {
                        Some(flight) => commands
                            .entity(entity)
                            .insert(crate::common::Flies(*flight)),
                        None => commands.entity(entity).remove::<crate::common::Flies>(),
                    };
                }
            }
            ServerMessage::Asleep(id, asleep) => {
                if let Some(&entity) = others.0.get(id) {
                    match asleep {
                        true => commands.entity(entity).insert(crate::common::Asleep),
                        false => commands.entity(entity).remove::<crate::common::Asleep>(),
                    };
                }
            }
            ServerMessage::Gripping(id, gripping) => {
                if let Some(&entity) = others.0.get(id) {
                    match gripping {
                        true => commands.entity(entity).insert(crate::common::Gripping),
                        false => commands.entity(entity).remove::<crate::common::Gripping>(),
                    };
                }
            }
            // Dying: it falls, for `butcher` to keep as a body.
            ServerMessage::EntityGone { id, died: true } => {
                if let Some(entity) = others.0.remove(id) {
                    fall::let_fall(&mut commands, entity, *id, time.elapsed_secs());
                }
            }
            ServerMessage::EntityGone { id, .. } => {
                if let Some(entity) = others.0.remove(id) {
                    commands.entity(entity).despawn();
                }
            }
            // A new connection knows nothing of this.
            ServerMessage::Welcome { .. } if detect.0 => {
                *on_level = false;
                to_server.write(ToServer(ClientMessage::DevDetectMonsters(true)));
                for (_, entity) in others.0.drain() {
                    commands.entity(entity).despawn();
                }
            }
            // Another map, or a new connection: the server says who is there.
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel(_)
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. }
            | ServerMessage::Teleported { .. } => {
                *on_level = match message {
                    ServerMessage::EnterLevel(_) | ServerMessage::EnterHall { .. } => true,
                    ServerMessage::Teleported { .. } => *on_level,
                    _ => false,
                };
                for (_, entity) in others.0.drain() {
                    commands.entity(entity).despawn();
                }
            }
            _ => {}
        }
    }
}

/// The player's own token shows what kind of creature they are.
fn show_own_kind(
    carried: Res<Carried>,
    mut drawn: Local<Option<CreatureKind>>,
    player: Single<(&mut Icon, &mut Token), With<Player>>,
) {
    let kind = carried.0.creature;
    if *drawn == Some(kind) {
        return;
    }
    let first = drawn.is_none();
    *drawn = Some(kind);
    // A human keeps the picture they start with.
    if first && kind == CreatureKind::Human {
        return;
    }
    let (mut icon, mut token) = player.into_inner();
    icon.0 = match kind {
        CreatureKind::Human => "monsters/humanarcher.png".into(),
        other => picture(other).into(),
    };
    token.size = picture_size(kind);
}

#[cfg(test)]
mod tests;
