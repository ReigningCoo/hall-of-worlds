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
        gates.standing.insert((0, 0), Entity::PLACEHOLDER);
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
