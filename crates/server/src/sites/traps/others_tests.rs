//! Traps among several players: one that a player sets off reaches the
//! others there in the same tick, once each, and its burst is told only to
//! those who see it.

use shared::bonus::Source;
use shared::poi::PoiKind;
use shared::protocol::{CharacterId, ClientLink, ClientMessage, ServerMessage, SpellNews};
use shared::ranged::Tangle;
use shared::trap::{Device, SetTrap, Setter, TrapBurst, TrapPiece};

use super::play_tests::{cave, cell, place, set, snare};
use super::{TrapNow, TrapPlace, Victim, run_traps, set_off, stepped};
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// Two players in the cave of `play_tests`, `trap` in the cell `to` (the
/// first's step away), the second standing there.
struct Two {
    clients: Vec<Client>,
    ends: Vec<ClientLink>,
    world: ServerWorld,
    place: TrapPlace,
    from: (i64, i64),
    to: (i64, i64),
}

fn two(trap: impl FnOnce((i64, i64)) -> SetTrap) -> Two {
    let mut cave = cave();
    let trap = trap(cave.to);
    set(&mut cave.test, trap);
    let here = place(&cave.test);
    let first = cave.test;
    let mut second = TestClient::of(first.world);
    second.client.character_id = Some(CharacterId(new_id()));
    second.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::RockCave,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    assert_eq!(place(&second), here);
    let visit = second.client.visit.as_mut().unwrap();
    visit.move_for_test(cave.to);
    Two {
        clients: vec![first.client, second.client],
        ends: vec![first.end, second.end],
        world: second.world,
        place: here,
        from: cave.from,
        to: cave.to,
    }
}

fn snares(client: &Client) -> usize {
    let snared = Source::Entangled(Tangle::Snared);
    let effects = &client.sheet.effects.0;
    effects.iter().filter(|e| e.source == snared).count()
}

fn bursts(end: &ClientLink) -> Vec<TrapBurst> {
    std::iter::from_fn(|| end.receive().ok().flatten())
        .filter_map(|message| match message {
            ServerMessage::Spell(SpellNews::TrapBurst(burst)) => Some(burst),
            _ => None,
        })
        .collect()
}

#[test]
fn a_trap_one_player_steps_on_catches_another_there_too() {
    let mut two = two(|at| snare(at, Setter::Site));
    let first = two.clients[0].visit.as_mut().unwrap();
    first.move_for_test(two.to);
    stepped(&mut two.clients[0], &mut two.world);
    assert_eq!(snares(&two.clients[0]), 1);
    run_traps(&mut two.clients, &mut two.world);
    assert_eq!(snares(&two.clients[0]), 1, "caught once");
    assert_eq!(snares(&two.clients[1]), 1, "the other is caught too");
    assert_eq!(two.world.traps.holds.len(), 2);
    assert!(two.world.traps.reaching.is_empty());
}

#[test]
fn a_characters_trap_catches_no_other_player() {
    let mut two = two(|at| snare(at, Setter::Character(new_id())));
    let first = two.clients[0].visit.as_mut().unwrap();
    first.move_for_test(two.to);
    stepped(&mut two.clients[0], &mut two.world);
    run_traps(&mut two.clients, &mut two.world);
    assert_eq!(snares(&two.clients[0]) + snares(&two.clients[1]), 0);
}

#[test]
fn a_burst_is_told_only_to_those_who_see_it_and_later_to_those_who_come() {
    let mut gas = None;
    let mut two = two(|at| {
        let device = TrapPiece::Device(Device::Gas);
        let quality = shared::item::Quality::Common;
        let trap = SetTrap::new(new_id(), device, cell(at), quality, Setter::Site);
        gas = Some(trap.id);
        trap
    });
    // The second stands where none of it can be seen.
    let to = two.to;
    let visit = two.clients[1].visit.as_mut().unwrap();
    let (left, top, wide, high) = visit.cells().bounds();
    let hidden = (top..top + high)
        .flat_map(|y| (left..left + wide).map(move |x| (x, y)))
        .find(|&at| {
            if !visit.cells().is_walkable(at.0, at.1) {
                return false;
            }
            visit.move_for_test(at);
            let mut round = (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy)));
            !round.any(|(dx, dy)| visit.can_see(to.0 + dx, to.1 + dy))
        });
    let hidden = hidden.expect("somewhere out of sight");
    visit.move_for_test(hidden);
    for end in &two.ends {
        bursts(end);
    }
    let now = TrapNow::of(&two.world);
    let trap = (two.place, gas.unwrap());
    set_off(&mut two.world, &mut two.clients, trap, Victim::Nobody, now);
    run_traps(&mut two.clients, &mut two.world);
    let first = bursts(&two.ends[0]);
    assert_eq!(first.len(), 1);
    assert!(first[0].cells.contains(&to));
    assert_eq!(first[0].seconds, shared::trap::CLOUD_SECONDS);
    assert!(bursts(&two.ends[1]).is_empty(), "nothing through the walls");
    // It comes to see it: told then, for what is left of it.
    let visit = two.clients[1].visit.as_mut().unwrap();
    visit.move_for_test(two.from);
    run_traps(&mut two.clients, &mut two.world);
    let second = bursts(&two.ends[1]);
    assert_eq!(second.len(), 1);
    assert!(second[0].cells.contains(&to));
    assert!(second[0].seconds < shared::trap::CLOUD_SECONDS);
    assert!(bursts(&two.ends[0]).is_empty(), "told once");
}
