use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use shared::creature::CreatureKind;
use shared::flight::Flight;
use shared::gender::Gender;
use shared::id::Id;
use shared::protocol::ServerMessage;

use super::super::read_server;
use super::*;
use crate::common::{
    Clickable, DetectMonsters, Flies, KnockedOut, LightSource, Lying, ModelMaterial, SmoothPosition,
};
use crate::connection::{FromServer, ToServer};
use crate::item_art::CreatureModels;

/// Marks a token, to tell it from one spawned anew.
#[derive(Component)]
struct Kept;

fn id() -> Id {
    Id::for_test(7)
}

fn look() -> EntityLook {
    EntityLook {
        id: id(),
        kind: CreatureKind::Wolf,
        gender: Gender::Female,
        name: None,
        appearance: shared::sheet::Appearance::default(),
        feeling: shared::sheet::Feeling::Neutral,
        x: 10,
        y: 20,
        worn: Vec::new(),
        mark: None,
        heading: shared::facing::Heading::WEST,
        boss: None,
        rank: None,
        void: false,
        stage: shared::livestock::Stage::Adult,
        light: 0,
        never_trades: false,
        sneaking: false,
        title: None,
        size: None,
        flight: None,
        asleep: false,
        gripping: false,
        companion: None,
        health: shared::mob::HealthSeen::FULL,
    }
}

fn stretch(to: (i64, i64)) -> ServerMessage {
    ServerMessage::Moves(vec![Stretch {
        id: id(),
        from: (10, 20),
        to,
        ticks: 5,
    }])
}

/// `read_server` alone, on the world map (positions are its points).
fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Others>()
        .init_resource::<Time>()
        .init_resource::<DetectMonsters>()
        .init_resource::<Wording>()
        .init_resource::<OwnGroup>()
        .init_resource::<CreatureModels>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<ModelMaterial>>()
        .init_resource::<Assets<SkinnedMeshInverseBindposes>>()
        .add_message::<FromServer>()
        .add_message::<ToServer>()
        .add_systems(Update, read_server);
    app
}

fn tell(app: &mut App, messages: impl IntoIterator<Item = ServerMessage>) {
    for message in messages {
        app.world_mut().write_message(FromServer(message));
    }
    app.update();
}

fn token(app: &App) -> Entity {
    app.world().resource::<Others>().0[&id()]
}

fn at(app: &App) -> (MapPosition, SpotPosition) {
    let token = app.world().entity(token(app));
    (
        *token.get::<MapPosition>().unwrap(),
        *token.get::<SpotPosition>().unwrap(),
    )
}

#[test]
fn a_move_told_with_the_first_sight_of_someone_counts() {
    let mut app = app();
    tell(
        &mut app,
        [ServerMessage::EntitySeen(look()), stretch((13, 24))],
    );
    let there = (
        MapPosition { x: 13, y: 24 },
        SpotPosition(Spot::new(13, 24)),
    );
    assert_eq!(at(&app), there);
    // Shown walking there from where they were first seen.
    let shown = app.world().get::<SmoothPosition>(token(&app)).unwrap();
    assert_eq!((shown.x, shown.y), (10.0, 20.0));
}

#[test]
fn someone_told_of_again_keeps_their_token_and_where_they_are_going() {
    let mut app = app();
    tell(&mut app, [ServerMessage::EntitySeen(look())]);
    let first = token(&app);
    app.world_mut().entity_mut(first).insert(Kept);
    tell(&mut app, [stretch((13, 24))]);
    let going = *app.world().get::<Goal>(first).unwrap();
    let lit = EntityLook {
        x: 13,
        y: 24,
        light: 6,
        flight: Some(Flight::Low),
        ..look()
    };
    tell(&mut app, [ServerMessage::EntitySeen(lit)]);
    assert_eq!(token(&app), first);
    let held = app.world().entity(first);
    assert!(held.contains::<Kept>());
    assert!(held.contains::<LightSource>() && held.contains::<Flies>());
    assert_eq!(*held.get::<Goal>().unwrap(), going);
}

#[test]
fn what_no_longer_holds_is_taken_off() {
    let mut app = app();
    let lit = EntityLook { light: 6, ..look() };
    tell(&mut app, [ServerMessage::EntitySeen(lit)]);
    let first = token(&app);
    let out = KnockedOut { fell: None };
    let lying = Lying {
        lift: 0.0,
        shift: 0.0,
        thick: 0.0,
        flat: false,
        fell: None,
    };
    (app.world_mut().entity_mut(first)).insert((out, lying, Clickable));
    tell(&mut app, [ServerMessage::EntitySeen(look())]);
    let held = app.world().entity(first);
    assert!(!held.contains::<LightSource>());
    assert!(!held.contains::<Clickable>());
    // Up again.
    assert!(!held.contains::<KnockedOut>() && !held.contains::<Lying>());
}

#[test]
fn a_change_of_kind_is_shown_on_the_same_token() {
    let mut app = app();
    tell(&mut app, [ServerMessage::EntitySeen(look())]);
    let first = token(&app);
    let bear = EntityLook {
        kind: CreatureKind::Bear,
        ..look()
    };
    tell(&mut app, [ServerMessage::EntitySeen(bear)]);
    assert_eq!(token(&app), first);
    let held = app.world().entity(first);
    assert_eq!(held.get::<Other>().unwrap().kind, CreatureKind::Bear);
    assert!(held.contains::<Morphing>());
}
