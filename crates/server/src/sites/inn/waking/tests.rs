use shared::dark_gate::PlanetGates;
use shared::world::WorldSeed;

use super::*;
use crate::connections::tests::TestClient;

fn gate(entrance: u8) -> GateAddress {
    GateAddress::for_world(WorldSeed::new(1), entrance).expect("one of the Hall's")
}

#[test]
fn the_way_back_is_never_by_the_dark_gate_they_died_at() {
    let test = TestClient::new();
    let PlanetGates::Dark(dark) = test.world.dark_gates.on_planet(gate(0).seed()) else {
        panic!("one of a planet's gates is dark");
    };
    let at = test.world.gate_position(dark).unwrap();
    let back = gate_back(&test.client, &test.world, at);
    assert_ne!(back, gate(dark).place());
    assert_eq!(back.address().seed(), gate(dark).seed());
    // Beside any other, it is that one.
    let working = (dark + 1) % 8;
    let at = test.world.gate_position(working).unwrap();
    assert_eq!(
        gate_back(&test.client, &test.world, at),
        gate(working).place()
    );
}

#[test]
fn a_gate_they_have_been_through_comes_before_a_nearer_one() {
    let mut test = TestClient::new();
    let PlanetGates::Dark(dark) = test.world.dark_gates.on_planet(gate(0).seed()) else {
        panic!("one of a planet's gates is dark");
    };
    let (near, known) = ((dark + 1) % 8, (dark + 2) % 8);
    test.client.went_through(gate(known).place().number());
    let at = test.world.gate_position(near).unwrap();
    assert_eq!(
        gate_back(&test.client, &test.world, at),
        gate(known).place()
    );
}
