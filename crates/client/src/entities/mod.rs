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
mod morph;
mod moving;
mod names;
mod pictures;
mod wind_up_bars;

use pictures::{picture, picture_size};

use std::collections::HashMap;

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::{ClientMessage, ServerMessage};
use shared::sheet::Feeling;

use crate::common::{Attitude, DetectMonsters, Icon, MapPosition, Other, SpotPosition, Token};
use crate::connection::{FromServer, ToServer};
use crate::inventory::Carried;
use crate::player::{Player, PlayerSystems};

use moving::{Goal, show_moving};

pub struct EntitiesPlugin;

impl Plugin for EntitiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Others>()
            .init_resource::<health_bars::SeenHealth>()
            .init_resource::<last_fight::LastFight>()
            .init_resource::<wind_up_bars::SeenWindUps>()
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
    mut positions: Query<(&mut MapPosition, &mut SpotPosition, &mut Goal), With<Other>>,
    mut on_level: Local<bool>,
    seen: Query<(
        &Other,
        &morph::SeenLooks,
        Option<&crate::common::Companioned>,
    )>,
    time: Res<Time>,
    detect: Res<DetectMonsters>,
    mut to_server: MessageWriter<ToServer>,
    mut drawing: dressed::Drawing,
    wording: Res<crate::common::Wording>,
    group: Res<crate::common::OwnGroup>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::EntitySeen(look) => {
                let (at, smooth) = moving::placed(*on_level, (look.x, look.y));
                let spawned = commands
                    .spawn((
                        Other {
                            id: look.id,
                            kind: look.kind,
                            feeling: look.feeling,
                            player: look.name.is_some() && look.companion.is_none(),
                            never_trades: look.never_trades,
                            size: look.size.unwrap_or(look.kind.def().size),
                        },
                        at,
                        // Where the server has it (units on a level).
                        SpotPosition(shared::spot::Spot::new(look.x, look.y)),
                        crate::common::Facing(look.heading),
                        smooth,
                        Goal::still(smooth),
                        Token {
                            size: picture_size(look.kind),
                            base: look.size.unwrap_or(look.kind.def().size),
                            attitude: attitude(look.feeling),
                            standing: true,
                            ..default()
                        },
                        Icon(picture(look.kind).into()),
                        morph::SeenLooks(look.appearance.clone()),
                        hover_name::hover_name(look, group.me, &wording.0),
                    ))
                    .id();
                if let Some(mark) = &look.mark {
                    commands
                        .entity(spawned)
                        .insert(crate::common::StaffMark(mark.shown().to_owned()));
                }
                if look.light > shared::dungeon::CARRIED_LIGHT {
                    // A burning lantern: others see by it too.
                    commands.entity(spawned).insert(crate::common::LightSource {
                        radius: look.light,
                        colour: crate::common::LANTERN_COLOUR,
                        darkvision: 0,
                    });
                }
                if look.sneaking {
                    commands.entity(spawned).insert(crate::common::Sneaks);
                }
                if let Some(flight) = look.flight {
                    commands
                        .entity(spawned)
                        .insert(crate::common::Flies(flight));
                }
                if let Some(title) = &look.title {
                    // The inn's folk: a click or tap talks to them (`talk`).
                    let occupied = crate::common::Occupied(title.occupation);
                    (commands.entity(spawned)).insert((occupied, crate::common::Clickable));
                }
                if look.void {
                    commands.entity(spawned).insert(crate::common::VoidSkin);
                }
                if let Some(boss) = &look.boss {
                    commands
                        .entity(spawned)
                        .insert(boss_look::SeenBoss(boss.clone()));
                }
                let picture = drawing.dressed_at(
                    look.kind,
                    (look.gender, look.stage, look.size),
                    &look.appearance,
                    &look.worn,
                );
                // Seen again as another kind: it changes into it.
                let old = others.0.insert(look.id, spawned);
                let was = old.and_then(|old| seen.get(old).ok());
                let was_out = was.map(|(.., c)| c.is_some_and(|c| c.companion.out));
                let now = time.elapsed_secs();
                companion::mark(&mut commands, spawned, look, was_out, now);
                let morph = was.filter(|(other, ..)| other.kind != look.kind).and_then(
                    |(other, morph::SeenLooks(appearance), _)| {
                        let from = (other.kind, appearance);
                        let to = (look.kind, &look.appearance);
                        drawing.morph(from, to, picture.clone(), time.elapsed_secs_f64())
                    },
                );
                match morph {
                    Some(morph) => {
                        commands.entity(spawned).insert(morph);
                    }
                    None => dressed::show(&mut commands, spawned, picture),
                }
                if let Some(old) = old {
                    commands.entity(old).despawn();
                }
            }
            ServerMessage::Moves(stretches) => {
                for stretch in stretches {
                    if let Some(&entity) = others.0.get(&stretch.id)
                        && let Ok((mut position, mut spot, mut goal)) = positions.get_mut(entity)
                    {
                        (*position, *goal) = moving::stretch(*on_level, stretch);
                        spot.0 = shared::spot::Spot::new(stretch.to.0, stretch.to.1);
                    }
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
