use bevy::ecs::system::RunSystemOnce;
use shared::dark_gate::GateState;
use shared::protocol::BrokenGate;
use shared::rune::KnownRunes;

use super::*;

#[test]
fn each_telling_takes_the_last_ones_place() {
    let mut world = World::new();
    world.init_resource::<Messages<FromServer>>();
    world.init_resource::<BrokenGates>();
    world.init_resource::<OwnEndgame>();
    world.init_resource::<BrokenLooks>();
    let gate = |place| BrokenGate {
        place,
        state: GateState::Dark,
        open: false,
    };
    let own = GateNews::Own {
        runes: KnownRunes::default(),
        won: true,
        past: false,
        learnt: None,
    };
    for news in [
        GateNews::Near(vec![gate(3), gate(9)]),
        own,
        GateNews::Near(vec![gate(9)]),
    ] {
        world.write_message(FromServer(ServerMessage::Gates(news)));
    }
    world.run_system_once(read_server).unwrap();
    let near: Vec<u32> = world.resource::<BrokenGates>().0.keys().copied().collect();
    assert_eq!(near, [9]);
    let own = world.resource::<OwnEndgame>();
    assert!(own.won && !own.past, "held back by their group");
}
