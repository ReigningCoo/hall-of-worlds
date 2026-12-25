use shared::dungeon::{Cell, Level};

use super::*;
use crate::connection::welcome_for_test;

const DOOR: (i64, i64) = (5, 5);

#[test]
fn a_door_asked_of_a_server_since_gone_may_be_asked_again() {
    let mut dungeon = CurrentDungeon {
        level: Level::new(0, 0, 10, 10),
        ..default()
    };
    dungeon.level.set(DOOR.0, DOOR.1, Cell::Door);
    let mut app = App::new();
    app.insert_resource(dungeon)
        .add_message::<FromServer>()
        .add_systems(Update, door_answers);
    let travel = Travel {
        door_asked: Some(DOOR),
        ..default()
    };
    let player = app.world_mut().spawn((Player, travel)).id();
    app.world_mut()
        .resource_mut::<CurrentDungeon>()
        .level
        .set_swing(DOOR.0, DOOR.1, shared::door::Swing::Closed);
    let asked = |app: &App| app.world().get::<Travel>(player).unwrap().door_asked;
    app.update();
    assert_eq!(asked(&app), Some(DOOR), "still waiting");
    app.world_mut()
        .write_message(FromServer(welcome_for_test()));
    app.update();
    assert_eq!(asked(&app), None);
}
