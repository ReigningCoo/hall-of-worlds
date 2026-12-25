use bevy::ecs::system::RunSystemOnce;

use super::*;

fn told(world: &mut World, news: RelightNews) -> Vec<ProgressAsk> {
    world.resource_mut::<Messages<FromServer>>().clear();
    world.resource_mut::<Messages<ProgressAsk>>().clear();
    world.write_message(FromServer(ServerMessage::Gates(GateNews::Relight(news))));
    let system = world.resource::<Relighting>().0;
    world.run_system(system).expect("runs");
    let asks = world.resource::<Messages<ProgressAsk>>();
    asks.iter_current_update_messages().cloned().collect()
}

/// The system, kept so that what it remembers lasts between runs.
#[derive(Resource)]
struct Relighting(bevy::ecs::system::SystemId);

fn world() -> World {
    let mut world = World::new();
    world.init_resource::<Time>();
    world.init_resource::<OwnAbility>();
    world.insert_resource(PlayerSpeed(100));
    world.init_resource::<Messages<FromServer>>();
    world.init_resource::<Messages<ProgressAsk>>();
    world.init_resource::<Messages<SpentEnergy>>();
    world.init_resource::<Messages<CancelledEnergy>>();
    let system = world.register_system(show_relighting);
    world.insert_resource(Relighting(system));
    world
}

fn winding_up(world: &mut World) -> bool {
    let check = |own: Res<OwnAbility>| own.is_winding_up(0.0);
    world.run_system_once(check).expect("runs")
}

#[test]
fn the_bar_goes_with_the_relighting() {
    let mut world = world();
    let started = RelightNews::Started { ticks: 200 };
    let cancel = |asks: &[ProgressAsk]| matches!(asks, [ProgressAsk::Cancel(_)]);
    assert_eq!(told(&mut world, started).len(), 1);
    assert!(winding_up(&mut world));
    assert!(cancel(&told(&mut world, RelightNews::Stopped)));
    assert!(!winding_up(&mut world));
    assert!(told(&mut world, RelightNews::Stopped).is_empty(), "no bar");
    assert!(told(&mut world, RelightNews::NotDark).is_empty(), "no bar");
    told(&mut world, started);
    let done = told(&mut world, RelightNews::Done);
    assert!(matches!(done[..], [ProgressAsk::Finish(_)]));
}
