//! Traps going off with their effects (traps plan PR 8): pits, nets,
//! deadfalls, arrow traps and fire.

use shared::bonus::Source;
use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::{Device, Fuel, SetTrap, Setter, TrapAt, TrapPiece};

use super::play_tests::{cave, cell, place, set, trap};
use super::{TrapNow, Victim, kindle, run_traps, set_off};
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

/// An arrow trap in the wall east of `at`, set off from there.
fn in_a_wall(at: (i64, i64)) -> SetTrap {
    let mut arrows = device(at, Device::ArrowTrap);
    let (x, y) = arrows.at.cell();
    let wall = (x + 1, y);
    arrows.at = TrapAt::Wall { x, y, wall };
    arrows
}

/// Sets `trap` in the cave and has it go off with nobody to aim at; its
/// arrows left.
fn left_with_no_mark(mut trap: SetTrap) -> u8 {
    let mut cave = cave();
    trap.arrows = 9;
    let id = trap.id;
    set(&mut cave.test, trap);
    let (at, now) = (place(&cave.test), TrapNow::of(&cave.test.world));
    let clients = std::slice::from_mut(&mut cave.test.client);
    set_off(&mut cave.test.world, clients, (at, id), Victim::Nobody, now);
    super::play_tests::trap(&mut cave.test, id).arrows
}

#[test]
fn with_no_mark_a_wall_trap_shoots_straight_out_and_a_chests_keeps_its_arrows() {
    let to = cave().to;
    let volley = shared::trap::ARROW_VOLLEY;
    assert_eq!(left_with_no_mark(in_a_wall(to)), 9 - volley);
    let mut chest = device(to, Device::ArrowTrap);
    let (x, y) = chest.at.cell();
    chest.at = TrapAt::Chest { x, y };
    assert_eq!(left_with_no_mark(chest), 9);
}

#[test]
fn an_arrow_trap_shoots_a_volley_and_keeps_the_rest() {
    let mut cave = cave();
    let mut arrows = in_a_wall(cave.to);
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
