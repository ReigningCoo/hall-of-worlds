use bevy::ecs::system::RunSystemOnce;

use super::*;

/// Whether both waters run, with a gate standing or none, and Reduce Motion
/// on or off.
fn runs(standing: bool, reduce_motion: bool) -> [bool; 2] {
    let mut world = World::new();
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Assets<GateWaterMaterial>>();
    world.init_resource::<WaterMaterials>();
    let mut preferences = Preferences::default();
    preferences.graphics.reduce_motion = reduce_motion;
    world.insert_resource(preferences);
    let mut gates = Gates::default();
    if standing {
        let stood = Standing {
            frame: Entity::PLACEHOLDER,
            gate: GatePlace::from_number(0),
            in_wilderness: false,
        };
        gates.standing.insert((0, 0), stood);
    }
    world.insert_resource(gates);
    world.run_system_once(run_water).unwrap();
    let waters = world.resource::<WaterMaterials>();
    let materials = world.resource::<Assets<GateWaterMaterial>>();
    [&waters.blue, &waters.orange].map(|water| materials.get(water).unwrap().extension.running())
}

#[test]
fn water_runs_while_gates_stand() {
    assert_eq!(runs(true, false), [true; 2]);
    assert_eq!(runs(false, false), [false; 2]);
}

#[test]
fn reduce_motion_stills_the_water() {
    assert_eq!(runs(true, true), [false; 2]);
}

/// Every gate standing in the stretch of the Hall whose cells count from
/// `origin`: its cell, and the gate its stone is.
fn standing(world: &mut World, origin: i64) -> Vec<((i64, i64), u32)> {
    let mut dungeon = world.resource_mut::<CurrentDungeon>();
    dungeon.enter(shared::protocol::LevelInfo {
        kind: LevelKind::Hall { origin },
        ruined: false,
        building: false,
        index: 0,
        levels: 1,
        basement: false,
        bounds: (-30, LEVEL_TOP, 60, LEVEL_ROWS),
        arrival: shared::spot::Spot::middle_of((0, 0)),
        entering_site: true,
        place_name: None,
        ground: Default::default(),
    });
    world.run_system_once(place_gates).unwrap();
    let frames: Vec<_> = world.resource::<Gates>().standing().collect();
    let stone = |frame| world.get::<GateStoneOf>(frame).unwrap().place;
    (frames.into_iter())
        .map(|(cell, frame)| (cell, stone(frame)))
        .collect()
}

/// Entering the Hall again further along, from in it: its cells are counted
/// from there, so the same cells have other gates.
#[test]
fn a_cell_that_is_another_gates_now_gets_that_gate() {
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<Assets<crate::hall_view::GateStoneMaterial>>();
    world.init_resource::<GateStone>();
    world.init_resource::<DrawnGround>();
    world.init_resource::<CurrentDungeon>();
    world.init_resource::<Gates>();
    for origin in [0, shared::hall::GATE_SPACING * 5] {
        let gates = standing(&mut world, origin);
        assert!(!gates.is_empty());
        for ((x, y), place) in gates {
            let gate = GatePlace::at(x + origin, y).unwrap();
            assert_eq!(place, gate.number(), "({x}, {y}) from {origin}");
        }
    }
}
