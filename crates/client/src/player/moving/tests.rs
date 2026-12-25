use bevy::prelude::*;

use super::{PlayerMoving, note_moving};
use crate::common::{
    EscortGait, Facing, GameClock, GameView, MapPosition, NearRivers, PlayerGait, PlayerSpeed,
    Preferences, Searching, SmoothPosition,
};
use crate::player::travel::travel;
use crate::player::{Arrived, Player, PlayerEnergy, Stepped, Travel, TravelTo};

#[test]
fn moving_while_a_journey_has_way_to_go_or_a_key_is_held() {
    let mut app = App::new();
    app.init_resource::<PlayerEnergy>()
        .init_resource::<PlayerMoving>()
        .add_systems(Update, note_moving);
    let player = app.world_mut().spawn((Player, Travel::default())).id();
    app.update();
    assert!(!app.world().resource::<PlayerMoving>().is_moving());

    let mut travel = app.world_mut().get_mut::<Travel>(player).unwrap();
    travel.route.push_back((1, 0));
    app.update();
    assert!(app.world().resource::<PlayerMoving>().is_moving());

    // Arrived; a key still held keeps it moving.
    let mut travel = app.world_mut().get_mut::<Travel>(player).unwrap();
    travel.route.clear();
    app.world_mut().resource_mut::<PlayerMoving>().keys = true;
    app.update();
    assert!(app.world().resource::<PlayerMoving>().is_moving());
    app.world_mut().resource_mut::<PlayerMoving>().keys = false;
    assert!(!app.world().resource::<PlayerMoving>().is_moving());
}

#[test]
fn entering_a_level_part_way_ends_a_journey_on_the_world_map() {
    let mut app = App::new();
    app.init_resource::<PlayerEnergy>()
        .init_resource::<PlayerMoving>()
        .init_resource::<Time>()
        .init_resource::<GameClock>()
        .init_resource::<PlayerSpeed>()
        .init_resource::<PlayerGait>()
        .init_resource::<EscortGait>()
        .init_resource::<Searching>()
        .init_resource::<NearRivers>()
        .init_resource::<Preferences>()
        .insert_resource(State::new(GameView::Dungeon))
        .add_message::<TravelTo>()
        .add_message::<Arrived>()
        .add_message::<Stepped>()
        .add_systems(Update, (travel, note_moving).chain());
    let journey = Travel {
        route: [(1, 0), (2, 0)].into(),
        ..Travel::default()
    };
    app.world_mut().spawn((
        Player,
        MapPosition::default(),
        SmoothPosition::default(),
        Facing(shared::facing::Heading::SOUTH),
        journey,
    ));
    app.update();
    assert!(!app.world().resource::<PlayerMoving>().is_moving());
}
