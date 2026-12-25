use shared::dungeon::{Cell, Level};
use shared::fungus::FungusPatch;

use super::*;

/// The player at (1, 1), with a full-grown patch at (6, 1).
fn app() -> App {
    let mut level = Level::new(0, 0, 10, 4);
    for y in 0..4 {
        for x in 0..10 {
            level.set(x, y, Cell::Ground);
        }
    }
    let def = Fungi::built_in().iter().next().expect("some fungus");
    let ripe = (0..1_000_000)
        .step_by(60)
        .map(|phase| FungusPatch {
            fungus: def.key.clone(),
            phase,
            picked: None,
        })
        .find(|patch| patch.can_pick(def, 0));
    level.set_fungus(6, 1, ripe.expect("full grown at some time"));
    let dungeon = CurrentDungeon {
        level,
        ..CurrentDungeon::default()
    };
    let mut app = App::new();
    app.insert_resource(dungeon)
        .init_resource::<HerbTable>()
        .init_resource::<ServerClock>()
        .init_resource::<HerbHeading>()
        .add_message::<TravelTo>()
        .add_message::<PickPlant>()
        .add_message::<TakeStep>()
        .add_message::<Walking>()
        .add_message::<Arrived>()
        .add_message::<ToServer>()
        .add_systems(Update, (aim_at_herbs, pick_on_arrival).chain());
    app.world_mut().spawn((Player, MapPosition { x: 1, y: 1 }));
    app
}

/// What was picked once the player got to the patch.
fn picked_on_arriving(app: &mut App) -> Vec<(i64, i64)> {
    app.update();
    app.world_mut().write_message(Arrived { x: 6, y: 1 });
    app.update();
    let mut sent = app.world_mut().resource_mut::<Messages<ToServer>>();
    sent.drain()
        .filter_map(|ToServer(message)| match message {
            ClientMessage::Pick { x, y } => Some((x, y)),
            _ => None,
        })
        .collect()
}

#[test]
fn only_a_journey_to_pick_picks() {
    let mut walking = app();
    walking.world_mut().write_message(TravelTo { x: 6, y: 1 });
    assert!(picked_on_arriving(&mut walking).is_empty());

    let mut picking = app();
    picking.world_mut().write_message(TravelTo { x: 6, y: 1 });
    picking.world_mut().write_message(PickPlant { x: 6, y: 1 });
    assert_eq!(picked_on_arriving(&mut picking), vec![(6, 1)]);
}

#[test]
fn another_journey_calls_picking_off() {
    let mut app = app();
    app.world_mut().write_message(TravelTo { x: 6, y: 1 });
    app.world_mut().write_message(PickPlant { x: 6, y: 1 });
    app.update();
    // To the same cell, but for something else.
    app.world_mut().write_message(TravelTo { x: 6, y: 1 });
    assert!(picked_on_arriving(&mut app).is_empty());
}
