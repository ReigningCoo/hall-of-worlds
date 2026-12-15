use shared::creature::CreatureKind;
use shared::flight::Flight;

use super::super::super::tests::{beside_a_mob, run};
use super::*;
use crate::connections::tests::TestClient;

fn bat(test: &mut TestClient) -> &mut Mob {
    &mut test.world.populations.0.values_mut().next().unwrap().mobs[0]
}

/// Sets the world's time to the first whole hour that is day (or night).
fn hour_of(test: &mut TestClient, day: bool) {
    let hour = (0..96)
        .find(|hour| {
            test.world.set_time(Some(f64::from(*hour) * 60.0), None);
            test.world.daytime() == day
        })
        .expect("days and nights");
    test.world.set_time(Some(f64::from(hour) * 60.0), None);
}

#[test]
fn a_bat_roosts_by_day_and_is_out_by_night() {
    let mut test = beside_a_mob(CreatureKind::Bat, 5);
    hour_of(&mut test, true);
    roost_all(&mut test.world);
    assert!(bat(&mut test).roosting());
    hour_of(&mut test, false);
    roost_all(&mut test.world);
    assert!(!bat(&mut test).roosting());
    // A wolf is never asleep, and has no wings to roost on.
    let mut wolf = beside_a_mob(CreatureKind::Wolf, 5);
    hour_of(&mut wolf, true);
    roost_all(&mut wolf.world);
    assert!(!bat(&mut wolf).roosting());
}

#[test]
fn a_roosting_bat_stays_landed_and_lets_someone_further_off_be() {
    let mut test = beside_a_mob(CreatureKind::Bat, 5);
    hour_of(&mut test, true);
    bat(&mut test).wings.as_mut().unwrap().now = Flight::High;
    roost_all(&mut test.world);
    run(&mut test, 40);
    let mob = bat(&mut test);
    assert!(mob.roosting());
    assert_eq!(mob.target, None);
    assert_eq!(mob.flight(), Some(Flight::Landed));
}
