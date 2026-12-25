use shared::bonus::Source;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::poi::PoiKind;
use shared::protocol::ClientMessage;
use shared::ranged::Tangle;
use shared::trap::{
    ByHand, Device, Safe, Safety, SafetyKind, SetTrap, Setter, TrapAsk, TrapAt, TrapPiece,
    TriggerItem,
};

use super::{TrapPlace, run_traps, traps_on};
use crate::connections::tests::TestClient;
use crate::entities::is_tangled;
use crate::ids::new_id;

/// A cave's first level with its mobs frozen and no traps, the player in
/// cell `from` with a cell `to` a step `step` away they can walk into.
pub(super) struct Cave {
    pub(super) test: TestClient,
    pub(super) from: (i64, i64),
    pub(super) to: (i64, i64),
    pub(super) step: (i64, i64),
}

pub(super) fn cave() -> Cave {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: PoiKind::RockCave,
        seed: 1,
        level: 0,
        ruin: 0,
    }]);
    test.world.mobs_frozen = true;
    let place = place(&test);
    test.world
        .site_mut(place.site)
        .levels
        .get_mut(&place.index)
        .unwrap()
        .traps = Some(Vec::new());
    let from = test.client.visit.as_ref().unwrap().position();
    for step in [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
    ] {
        test.steps(&[step]);
        let to = test.client.visit.as_ref().unwrap().position();
        if to == (from.0 + step.0, from.1 + step.1) {
            test.steps(&[(-step.0, -step.1)]);
            assert_eq!(test.client.visit.as_ref().unwrap().position(), from);
            return Cave {
                test,
                from,
                to,
                step,
            };
        }
    }
    panic!("nowhere to step");
}

pub(super) fn place(test: &TestClient) -> TrapPlace {
    let visit = test.client.visit.as_ref().unwrap();
    TrapPlace {
        site: visit.id,
        index: visit.index,
    }
}

pub(super) fn cell((x, y): (i64, i64)) -> TrapAt {
    TrapAt::Cell {
        x: x as i32,
        y: y as i32,
    }
}

pub(super) fn snare(at: (i64, i64), setter: Setter) -> SetTrap {
    let piece = TrapPiece::Device(Device::Snare);
    SetTrap::new(new_id(), piece, cell(at), Quality::Common, setter)
}

pub(super) fn set(test: &mut TestClient, trap: SetTrap) {
    let place = place(test);
    let level = test
        .world
        .site_mut(place.site)
        .levels
        .get_mut(&place.index)
        .unwrap();
    level.traps.get_or_insert_default().push(trap);
}

pub(super) fn trap(test: &mut TestClient, id: Id) -> SetTrap {
    let place = place(test);
    let traps = traps_on(&mut test.world, place);
    traps.iter().find(|trap| trap.id == id).unwrap().clone()
}

pub(super) fn snared(test: &TestClient) -> bool {
    let effects = &test.client.sheet.effects.0;
    effects
        .iter()
        .any(|e| e.source == Source::Entangled(Tangle::Snared))
}

fn tick(test: &mut TestClient) {
    run_traps(std::slice::from_mut(&mut test.client), &mut test.world);
}

#[test]
fn a_hidden_snare_stepped_into_holds_the_player_and_is_spent() {
    let mut cave = cave();
    let snare = snare(cave.to, Setter::Site);
    let id = snare.id;
    set(&mut cave.test, snare);
    cave.test.steps(&[cave.step]);
    assert!(snared(&cave.test));
    assert_eq!(cave.test.world.traps.holds.len(), 1);
    let sprung = trap(&mut cave.test, id);
    assert!(sprung.spent && !sprung.hidden);
}

#[test]
fn a_known_snare_or_a_characters_trap_is_passed() {
    let mut cave = cave();
    let mut known = snare(cave.to, Setter::Site);
    known.hidden = false;
    set(&mut cave.test, known);
    set(&mut cave.test, snare(cave.to, Setter::Character(new_id())));
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test));
    assert!(cave.test.world.traps.holds.is_empty());
}

#[test]
fn the_held_break_free_or_are_held_again_each_second() {
    let mut cave = cave();
    set(&mut cave.test, snare(cave.to, Setter::Site));
    cave.test.steps(&[cave.step]);
    for _ in 0..200 {
        let Some(hold) = cave.test.world.traps.holds.first_mut() else {
            return;
        };
        hold.next = 0;
        // A second on, so each try rolls afresh (the roll goes by the clock).
        let later = cave.test.world.server_clock.seconds() + 1.0;
        cave.test.world.server_clock = crate::clock::ServerClock::new(later);
        tick(&mut cave.test);
    }
    panic!("never broke free");
}

#[test]
fn a_tripwire_sets_off_its_linked_trap_a_step_later() {
    let mut cave = cave();
    // Known, so passed by stepping, but not when the wire sets it off.
    let mut snare = snare(cave.to, Setter::Site);
    snare.hidden = false;
    let piece = TrapPiece::Trigger(TriggerItem::Tripwire);
    let mut wire = SetTrap::new(
        new_id(),
        piece,
        cell(cave.to),
        Quality::Common,
        Setter::Site,
    );
    wire.links.next.push(snare.id);
    set(&mut cave.test, snare);
    set(&mut cave.test, wire);
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test));
    assert_eq!(cave.test.world.traps.due.len(), 1);
    cave.test.world.traps.due[0].due_ms = 0;
    tick(&mut cave.test);
    assert!(snared(&cave.test));
    assert!(cave.test.world.traps.due.is_empty());
}

#[test]
fn a_pulled_lever_makes_its_trap_safe() {
    let mut cave = cave();
    let mut snare = snare(cave.to, Setter::Site);
    let at = (cave.from.0 as i32, cave.from.1 as i32);
    snare.safety = Some(Safety::new(SafetyKind::Lever, at));
    let id = snare.id;
    let here = place(&cave.test);
    set(&mut cave.test, snare.clone());
    let pull = ClientMessage::Trap(TrapAsk::Work {
        at,
        by: ByHand::Pull,
    });
    cave.test.send(std::slice::from_ref(&pull));
    assert_eq!(trap(&mut cave.test, id).safe, Safe::Armed, "not found yet");
    cave.test.client.detect_trap(here, &snare);
    cave.test.send(&[pull]);
    assert_ne!(trap(&mut cave.test, id).safe, Safe::Armed);
    cave.test.steps(&[cave.step]);
    assert!(!snared(&cave.test));
}

#[test]
fn a_lock_is_turned_only_with_its_key() {
    let mut cave = cave();
    let mut snare = snare(cave.to, Setter::Site);
    let at = (cave.from.0 as i32, cave.from.1 as i32);
    let lock = new_id();
    snare.safety = Some(Safety::new(SafetyKind::Lock(lock), at));
    let id = snare.id;
    let here = place(&cave.test);
    cave.test.client.detect_trap(here, &snare);
    set(&mut cave.test, snare);
    let turn = ClientMessage::Trap(TrapAsk::Work {
        at,
        by: ByHand::Turn,
    });
    cave.test.send(std::slice::from_ref(&turn));
    assert_eq!(trap(&mut cave.test, id).safe, Safe::Armed);
    let mut key = Item::new(new_id(), ItemKind::Key);
    key.form = Some(ItemForm::key(lock));
    let inventory = &mut cave.test.client.inventory;
    inventory.give(key, StackLimits::NONE, &mut new_id).unwrap();
    cave.test.send(&[turn]);
    assert_ne!(trap(&mut cave.test, id).safe, Safe::Armed);
}

#[test]
fn fire_warms_a_heat_catch() {
    let mut cave = cave();
    let mut snare = snare(cave.to, Setter::Site);
    let at = (cave.to.0 as i32, cave.to.1 as i32);
    snare.safety = Some(Safety::new(SafetyKind::HeatCatch, at));
    let id = snare.id;
    set(&mut cave.test, snare);
    let visit = cave.test.client.visit.as_ref().unwrap();
    assert!(super::heat(&mut cave.test.world, visit, cave.to));
    assert!(matches!(trap(&mut cave.test, id).safe, Safe::Until(_)));
}

#[test]
fn a_mob_sets_off_a_characters_trap_and_not_its_own_levels() {
    for (setter, caught) in [(Setter::Character(new_id()), true), (Setter::Site, false)] {
        let mut cave = cave();
        let place = place(&cave.test);
        let population = (place.site, place.index);
        let mobs = crate::entities::trapped::mobs_for_traps(&cave.test.world, population);
        let mob = mobs.first().expect("a mob in the cave");
        set(&mut cave.test, snare(mob.cell, setter));
        let away = (mob.cell.0 + 1, mob.cell.1);
        let seen = [(mob.id, away)].into_iter().collect();
        cave.test.world.traps.mob_cells.insert(population, seen);
        tick(&mut cave.test);
        let tangled = is_tangled(&mut cave.test.world, population, mob.id, Tangle::Snared);
        assert_eq!(tangled, caught);
    }
}
