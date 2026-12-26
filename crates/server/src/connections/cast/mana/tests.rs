//! Several Manas in one spell, together held to what it cost.

use shared::vitals::{Points, Vital};

use super::super::creatures::present;
use super::*;
use crate::connections::tests::TestClient;

/// A master of Magic, casting on themselves off levels, with `mana` whole
/// points of it left.
fn master(mana: u32) -> TestClient {
    let mut test = TestClient::new();
    test.client.sheet.skills.set_all(100);
    test.client.sheet.vitals.fill();
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    let spare = limits.mana.checked_sub(mana).expect("Mana to spare");
    let vitals = &mut test.client.sheet.vitals;
    vitals.drain_mana(Points::whole(spare), limits, tick);
    test
}

/// Lands two Manas (given, or drained) in turn on the caster, of a spell that
/// cost 5: what could still be given or given back after each.
fn land_two(test: &mut TestClient, gives: bool) -> [u32; 2] {
    let tick = test.world.action_clock.ticks();
    let clients = std::slice::from_mut(&mut test.client);
    let caster = Caster::of_player(clients, 0);
    let about = present(clients, &caster, &test.world, None).expect("the caster");
    let cost = Points::whole(5);
    let mut at = Landing {
        present: &about,
        place: None,
        index: 0,
        tick,
        cost,
        mana_left: cost.milli(),
        away: Vec::new(),
        pull: Vec::new(),
        item: None,
        breath: None,
    };
    [(); 2].map(|()| {
        mana_targets(clients, &caster, &mut test.world, &mut at, &[0], (gives, 1));
        at.mana_left
    })
}

#[test]
fn manas_together_give_no_more_than_the_spell_cost() {
    let mut test = master(1);
    assert_eq!(land_two(&mut test, true), [0, 0], "all of it, once");
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    let mana = test.client.sheet.vitals.at(Vital::Mana, limits, tick);
    assert_eq!(mana, Points::whole(6));
}

#[test]
fn drained_mana_comes_back_no_more_than_the_spell_cost() {
    let mut test = master(10);
    let [_, left] = land_two(&mut test, false);
    assert_eq!(left, 0);
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    let mana = test.client.sheet.vitals.at(Vital::Mana, limits, tick);
    assert!(mana < Points::whole(10), "{mana:?}");
}
