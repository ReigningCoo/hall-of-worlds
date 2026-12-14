//! Traps going off with their effects (traps plan PR 8): pits, nets,
//! deadfalls, arrow traps and fire.

use shared::bonus::Source;
use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::{Device, Fuel, SetTrap, Setter, TrapPiece};

use super::play_tests::{cave, cell, place, set, trap};
use super::{kindle, run_traps};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

fn device(at: (i64, i64), device: Device) -> SetTrap {
    let piece = TrapPiece::Device(device);
    SetTrap::new(new_id(), piece, cell(at), Quality::Common, Setter::Site)
}

fn tangled(test: &TestClient, tangle: Tangle) -> bool {
    let effects = &test.client.sheet.effects.0;
    effects
        .iter()
        .any(|e| e.source == Source::Entangled(tangle))
}

fn health(test: &TestClient) -> String {
    format!("{:?}", test.client.sheet.vitals.health)
}

#[test]
fn a_pit_keeps_the_player_in_and_a_spiked_one_harms() {
    let mut cave = cave();
    let before = health(&cave.test);
    set(
        &mut cave.test,
        device(cave.to, Device::Pit { spikes: true }),
    );
    cave.test.steps(&[cave.step]);
    assert!(tangled(&cave.test, Tangle::InPit));
    assert_eq!(cave.test.world.traps.holds.len(), 1);
    assert_ne!(health(&cave.test), before);
}

#[test]
fn a_net_tangles_the_player_in_its_area() {
    let mut cave = cave();
    // Set beside the cell stepped into: its area still reaches it.
    let beside = (cave.to.0 + cave.step.0, cave.to.1 + cave.step.1);
    let mut net = device(beside, Device::Net);
    net.hidden = false;
    let mut wire = device(cave.to, Device::Alarm);
    wire.links.next.push(net.id);
    set(&mut cave.test, net);
    set(&mut cave.test, wire);
    cave.test.steps(&[cave.step]);
    for due in &mut cave.test.world.traps.due {
        due.due_ms = 0;
    }
    run_traps(
        std::slice::from_mut(&mut cave.test.client),
        &mut cave.test.world,
    );
    assert!(tangled(&cave.test, Tangle::Netted));
}

#[test]
fn a_deadfall_knocks_down_and_harms_without_holding() {
    let mut cave = cave();
    let before = health(&cave.test);
    set(&mut cave.test, device(cave.to, Device::Deadfall));
    cave.test.steps(&[cave.step]);
    assert!(tangled(&cave.test, Tangle::Tripped));
    assert!(cave.test.world.traps.holds.is_empty());
    assert_ne!(health(&cave.test), before);
}

#[test]
fn an_arrow_trap_shoots_a_volley_and_keeps_the_rest() {
    let mut cave = cave();
    let mut arrows = device(cave.to, Device::ArrowTrap);
    arrows.arrows = 9;
    let id = arrows.id;
    set(&mut cave.test, arrows);
    cave.test.steps(&[cave.step]);
    let left = trap(&mut cave.test, id);
    assert_eq!(left.arrows, 9 - shared::trap::ARROW_VOLLEY);
}

#[test]
fn fire_sets_off_a_flaming_trap_which_burns_and_spreads() {
    let mut cave = cave();
    let at = cave.to;
    set(&mut cave.test, device(at, Device::Flaming(Fuel::Oil)));
    let here = place(&cave.test);
    kindle(&mut cave.test.world, here, (at.0 as i32, at.1 as i32), 0);
    run_traps(
        std::slice::from_mut(&mut cave.test.client),
        &mut cave.test.world,
    );
    assert_eq!(cave.test.world.traps.burning.len(), 1);
    // The cells round it catch a second later.
    assert!(!cave.test.world.traps.kindled.is_empty());
}
