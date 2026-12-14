//! Traps and secret doors one member learns, learnt by the others
//! (`found.rs`, traps plan PR 5).

use shared::door::Swing;
use shared::item::Quality;
use shared::poi::ChunkPos;
use shared::trap::{Device, SetTrap, Setter, TrapAt, TrapPiece};

use super::Room;
use crate::connections::group::{Found, share_found};
use crate::ids::new_id;
use crate::sites::traps::TrapPlace;
use crate::storage::SiteId;

fn site() -> SiteId {
    SiteId::Poi(ChunkPos { x: 3, y: -4 })
}

fn hidden_snare() -> SetTrap {
    let piece = TrapPiece::Device(Device::Snare);
    let at = TrapAt::Cell { x: 5, y: 6 };
    SetTrap::new(new_id(), piece, at, Quality::Common, Setter::Site)
}

#[test]
fn a_trap_one_member_finds_is_known_to_the_others_and_nobody_else() {
    let mut room = Room::new(6);
    room.join(0, 1);
    let place = TrapPlace {
        site: site(),
        index: 2,
    };
    let trap = hidden_snare();
    assert!(room.clients[0].learn_trap(place, &trap, false));
    share_found(&mut room.clients);
    let mate = room.clients[1].remembered_trap(place, trap.id).unwrap();
    assert_eq!((mate.at, mate.piece), (trap.at, None));
    assert!(room.clients[2].remembered_trap(place, trap.id).is_none());

    // Identified later, and the mate learns its kind; it is never forgotten
    // by finding it again.
    room.clients[0].learn_trap(place, &trap, true);
    share_found(&mut room.clients);
    room.clients[0].learn_trap(place, &trap, false);
    share_found(&mut room.clients);
    let mate = room.clients[1].remembered_trap(place, trap.id).unwrap();
    assert_eq!(mate.piece, Some(trap.piece));
    assert!(room.clients[1].knows_trap(place, &trap));
}

#[test]
fn a_secret_door_one_member_finds_is_known_to_the_others() {
    let mut room = Room::new(6);
    room.join(0, 1);
    let places = vec![(site(), 0, (7, 8))];
    let swing = Swing::Closed;
    room.clients[0].found(Found::Door { places, swing });
    share_found(&mut room.clients);
    let doors = |n: usize| room.clients[n].character.doors.get(&site()).cloned();
    let mate = doors(1).and_then(|site| site.get(&0).cloned()).unwrap();
    assert_eq!(mate.get(&(7, 8)), Some(&Swing::Closed));
    assert!(doors(2).is_none());
    // The queue is emptied either way.
    share_found(&mut room.clients);
}
