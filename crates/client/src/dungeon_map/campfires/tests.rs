use shared::dungeon::{Cell, Level, Sight};

use super::*;

/// How many flames are drawn, and how many lights shine.
fn drawn(app: &mut App) -> (usize, usize) {
    let world = app.world_mut();
    let flames = world.query::<&Flame>().iter(world).count();
    let lights = world.query::<&LightSource>().iter(world).count();
    (flames, lights)
}

/// Cells come a little before they are seen: a fire there only gives light.
#[test]
fn a_fire_is_drawn_once_its_cell_is_seen() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<DrawnFires>()
        .init_resource::<DrawnGround>()
        .init_resource::<Shown>()
        .add_systems(Update, update_campfires);
    let mut level = Level::new(0, 0, 8, 8);
    level.set(3, 3, Cell::Ground);
    level.set_campfire(3, 3, Some(3));
    app.insert_resource(CurrentDungeon {
        remembered: Sight::new(&level),
        level,
        ..CurrentDungeon::default()
    });
    app.world_mut().spawn((DungeonScene, Transform::default()));
    app.update();
    assert_eq!(drawn(&mut app), (0, 1));

    // Seen now, which marks nothing but `Shown` changed (`update_meshes`).
    let mut dungeon = app.world_mut().resource_mut::<CurrentDungeon>();
    dungeon.bypass_change_detection().remembered.insert(3, 3);
    app.world_mut().resource_mut::<Shown>().looks += 1;
    app.update();
    let (flames, lights) = drawn(&mut app);
    assert!(flames > 0);
    assert_eq!(lights, 1);
}
