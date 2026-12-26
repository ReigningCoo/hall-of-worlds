use shared::creature::CreatureKind;

use super::super::tests::{beside_a_mob, run};
use super::*;
use crate::connections::tests::TestClient;

fn dragon(test: &mut TestClient) -> &mut Mob {
    &mut test.world.populations.0.values_mut().next().unwrap().mobs[0]
}

fn going_for(test: &mut TestClient) {
    let (player, at) = (
        test.client.entity_id(),
        test.client.visit.as_ref().unwrap().spot().cell(),
    );
    let mob = dragon(test);
    mob.doing = Doing::Going {
        after: player,
        last_seen: at,
        gap: ATTACK_GAP,
    };
    mob.target = Some(player);
}

#[test]
fn only_one_up_in_a_fight_swoops() {
    let mut test = beside_a_mob(CreatureKind::Dragon, 2);
    dragon(&mut test).fly_for_test(Flight::High);
    assert_eq!(dragon(&mut test).circles(), None);
    going_for(&mut test);
    assert!(dragon(&mut test).circles().is_some());
    dragon(&mut test).fly_for_test(Flight::Low);
    assert_eq!(dragon(&mut test).circles(), None);
    assert_eq!(dived(dragon(&mut test), 1000), 500);
    dragon(&mut test).fly_for_test(Flight::Landed);
    assert_eq!(dived(dragon(&mut test), 1000), 1000);
}

#[test]
fn in_a_fight_it_goes_up_dives_and_always_lands_again() {
    let mut test = beside_a_mob(CreatureKind::Dragon, 2);
    test.client.god_mode = false;
    going_for(&mut test);
    let (mut up, mut longest) = (0_u32, 0_u32);
    let mut heights = Vec::new();
    for _ in 0..900 {
        // Never killed, so the fight goes on.
        test.client.sheet.vitals = Default::default();
        run(&mut test, 1);
        let flight = dragon(&mut test).flight().unwrap();
        if heights.last() != Some(&flight) {
            heights.push(flight);
        }
        up = if flight == Flight::Landed { 0 } else { up + 1 };
        longest = longest.max(up);
    }
    let swoop = [Flight::Landed, Flight::High, Flight::Low, Flight::Landed];
    assert!(heights.windows(4).any(|seen| seen == swoop), "{heights:?}");
    // Five seconds, and a breath held at most.
    assert!((60..=160).contains(&longest), "{longest}");
}
