//! What players know of traps (traps plan PR 5): passing what they know,
//! learning what goes off on them, checking again within 2 cells, seeing
//! traps not hidden, Search's "trap here", and what the client is told.

use shared::id::Id;
use shared::trap::{Device, Look, Setter, TrapPiece};

use super::play_tests::{cave, place, set, snare, snared};
use super::{TrapPlace, keep_known_traps};
use crate::connections::tests::TestClient;

fn keep(test: &mut TestClient) {
    keep_known_traps(std::slice::from_mut(&mut test.client), &mut test.world);
}

fn remove(test: &mut TestClient, id: Id) {
    let place = place(test);
    let level = test.world.site_mut(place.site).levels.get_mut(&place.index);
    let traps = level.unwrap().traps.as_mut().unwrap();
    traps.retain(|trap| trap.id != id);
}

fn known(test: &TestClient, place: TrapPlace, id: Id) -> Option<Option<TrapPiece>> {
    test.client
        .remembered_trap(place, id)
        .map(|known| known.piece)
}

#[test]
fn a_found_snare_is_passed_and_one_set_off_is_known_with_its_kind() {
    let mut cave = cave();
    let place = place(&cave.test);
    let found = snare(cave.to, Setter::Site);
    cave.test.client.learn_trap(place, &found, false);
    set(&mut cave.test, found);
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test));

    let mut cave = super::play_tests::cave();
    let hidden = snare(cave.to, Setter::Site);
    let id = hidden.id;
    set(&mut cave.test, hidden);
    assert_eq!(known(&cave.test, place, id), None);
    cave.test.steps(&[cave.step]);
    assert!(snared(&cave.test));
    let snare = Some(TrapPiece::Device(Device::Snare));
    assert_eq!(known(&cave.test, place, id), Some(snare));
}

#[test]
fn a_known_trap_gone_is_forgotten_only_within_two_cells() {
    let mut cave = cave();
    let place = place(&cave.test);
    let near = snare(cave.to, Setter::Site);
    let far = snare((cave.from.0 + 20, cave.from.1), Setter::Site);
    for trap in [&near, &far] {
        cave.test.client.learn_trap(place, trap, false);
    }
    set(&mut cave.test, near.clone());
    keep(&mut cave.test);
    assert!(known(&cave.test, place, near.id).is_some());

    remove(&mut cave.test, near.id);
    keep(&mut cave.test);
    assert_eq!(known(&cave.test, place, near.id), None);
    // Too far to check: still known, and still told.
    assert_eq!(known(&cave.test, place, far.id), Some(None));
    let told = &cave.test.client.ground_told.traps.as_ref().unwrap().1;
    assert_eq!(told.len(), 1);
    assert_eq!(
        (told[0].id, told[0].piece, told[0].seen),
        (far.id, None, false)
    );
}

#[test]
fn a_trap_not_hidden_in_sight_is_known_with_its_kind() {
    let mut cave = cave();
    let place = place(&cave.test);
    let mut open = snare(cave.to, Setter::Site);
    open.hidden = false;
    let id = open.id;
    set(&mut cave.test, open);
    keep(&mut cave.test);
    let snare = Some(TrapPiece::Device(Device::Snare));
    assert_eq!(known(&cave.test, place, id), Some(snare));
    let told = &cave.test.client.ground_told.traps.as_ref().unwrap().1;
    assert!(
        told.iter()
            .any(|t| t.id == id && t.seen && t.piece == snare)
    );
}

#[test]
fn a_trap_not_hidden_is_told_only_once_seen() {
    let mut cave = cave();
    // Off past every wall of the level.
    let mut open = snare((cave.from.0 + 500, cave.from.1), Setter::Site);
    open.hidden = false;
    set(&mut cave.test, open);
    keep(&mut cave.test);
    let told = &cave.test.client.ground_told.traps.as_ref().unwrap().1;
    assert!(told.is_empty());
}

#[test]
fn searching_finds_a_hidden_trap_in_reach_without_its_kind() {
    let mut cave = cave();
    let place = place(&cave.test);
    let hidden = snare(cave.to, Setter::Site);
    let id = hidden.id;
    set(&mut cave.test, hidden);
    let map = cave.test.client_map();
    let found = (0..2000).any(|second| {
        let (client, world) = (&mut cave.test.client, &mut cave.test.world);
        client.look_for_traps(world, (second, map), Look::Searching, (100, 0))
    });
    assert!(found);
    assert_eq!(known(&cave.test, place, id), Some(None));
}
