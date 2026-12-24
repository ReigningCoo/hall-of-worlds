//! Traps of a place set into the wilderness, going off among the mobs of the
//! live area it is in.

use shared::item::Quality;
use shared::ranged::Tangle;
use shared::trap::{Device, Fuel, SetTrap, Setter, TrapPiece};

use super::play_tests::cell;
use super::{TrapNow, TrapPlace, Victim, run_traps, set_off};
use crate::connections::tests::TestClient;
use crate::entities::{Mob, at_a_farm, is_tangled};
use crate::ids::new_id;
use crate::storage::SiteId;

/// A farm in the wilderness with one trap, `device`, in the cell one of its
/// animals stands in, gone off; and that animal as it was.
fn gone_off(device: Device) -> (TestClient, Mob) {
    let (mut test, farm) = at_a_farm();
    test.world.mobs_frozen = true;
    let place = TrapPlace {
        site: SiteId::Poi(farm.chunk),
        index: 0,
    };
    let visit = test.client.visit.as_ref().unwrap();
    let mobs = &test.world.populations.0[&visit.population()].mobs;
    let (mob, at) = (mobs.iter())
        .find_map(|mob| {
            let (on, at) = visit.trap_cell(mob.position)?;
            (on == place).then(|| (mob.clone(), at))
        })
        .expect("an animal on the farm");
    let at = cell((i64::from(at.0), i64::from(at.1)));
    let piece = TrapPiece::Device(device);
    let trap = SetTrap::new(new_id(), piece, at, Quality::Legendary, Setter::Site);
    let id = trap.id;
    let levels = &mut test.world.site_mut(place.site).levels;
    levels.entry(0).or_default().traps = Some(vec![trap]);
    let now = TrapNow::of(&test.world);
    let clients = std::slice::from_mut(&mut test.client);
    set_off(&mut test.world, clients, (place, id), Victim::Nobody, now);
    (test, mob)
}

fn population(test: &TestClient) -> (SiteId, u32) {
    test.client.visit.as_ref().unwrap().population()
}

fn now(test: &TestClient, was: &Mob) -> Mob {
    let mobs = &test.world.populations.0[&population(test)].mobs;
    let mob = mobs.iter().find(|mob| mob.id == was.id);
    mob.expect("still alive").clone()
}

#[test]
fn an_alarm_is_heard_by_mobs_in_the_wilderness() {
    let (test, mob) = gone_off(Device::Alarm);
    let heard = &test.world.populations.0[&population(&test)];
    assert!(heard.heard_for_test(mob.position));
}

#[test]
fn a_net_tangles_mobs_in_the_wilderness_and_keeps_hold() {
    let (mut test, mob) = gone_off(Device::Net);
    let place = population(&test);
    assert!(is_tangled(&mut test.world, place, mob.id, Tangle::Netted));
    let held = &test.world.traps.holds;
    let hold = held
        .iter()
        .find(|hold| hold.victim == Victim::Mob { place, id: mob.id });
    let at = hold.expect("held").cell;
    assert_eq!((i64::from(at.0), i64::from(at.1)), mob.position);
}

#[test]
fn gas_poisons_mobs_in_the_wilderness() {
    let (test, mob) = gone_off(Device::Gas);
    let [_, was] = mob.state_for_test();
    let [_, is] = now(&test, &mob).state_for_test();
    assert_ne!(is, was);
}

#[test]
fn fire_burns_mobs_in_the_wilderness() {
    let (mut test, mob) = gone_off(Device::Flaming(Fuel::Oil));
    let health = |test: &TestClient| {
        let mobs = &test.world.populations.0[&population(test)].mobs;
        let mob = mobs.iter().find(|one| one.id == mob.id);
        mob.map(|mob| mob.state_for_test()[0].clone())
    };
    let exploded = health(&test);
    assert_ne!(exploded, Some(mob.state_for_test()[0].clone()));
    // And on for a second.
    for fire in &mut test.world.traps.burning {
        fire.next_ms = 0;
    }
    run_traps(std::slice::from_mut(&mut test.client), &mut test.world);
    assert!(exploded.is_none() || health(&test) != exploded, "burns on");
}
