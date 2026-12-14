use shared::protocol::{ClientMessage, DevSafety, DevTraps};
use shared::trap::{Device, Setter, TrapPiece};

use super::play_tests::{cave, cell, place, set, snare};
use super::traps_on;

const SNARE: TrapPiece = TrapPiece::Device(Device::Snare);

#[test]
fn set_trap_here_puts_a_known_site_trap_under_the_player_with_its_safety() {
    let mut cave = cave();
    let ask = DevTraps::SetHere {
        piece: SNARE,
        safety: Some(DevSafety::Lever),
    };
    cave.test.send(&[ClientMessage::DevTraps(ask)]);
    let place = place(&cave.test);
    let traps = traps_on(&mut cave.test.world, place).to_vec();
    assert_eq!(traps.len(), 1);
    assert_eq!(traps[0].at, cell(cave.from));
    assert_eq!(traps[0].setter, Setter::Site);
    assert!(traps[0].safety.is_some());
    let known = cave
        .test
        .client
        .remembered_trap(place, traps[0].id)
        .unwrap();
    assert_eq!(known.piece, Some(SNARE));
}

#[test]
fn show_all_traps_tells_the_player_of_every_trap_on_the_level() {
    let mut cave = cave();
    let hidden = snare(cave.to, Setter::Site);
    let id = hidden.id;
    set(&mut cave.test, hidden);
    let place = place(&cave.test);
    assert!(cave.test.client.remembered_trap(place, id).is_none());
    cave.test
        .send(&[ClientMessage::DevTraps(DevTraps::ShowAll)]);
    let known = cave.test.client.remembered_trap(place, id).unwrap();
    assert_eq!(known.piece, Some(SNARE));
}
