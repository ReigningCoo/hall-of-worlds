use shared::clearance::Footing;
use shared::creature::CreatureKind;
use shared::flight::{Flight, LAND_AFTER_TICKS};
use shared::protocol::ServerMessage;

use super::super::tests::beside_a_mob;
use super::*;
use crate::connections::tests::TestClient;

fn pigeon(test: &mut TestClient) -> &mut Mob {
    &mut test.world.populations.0.values_mut().next().unwrap().mobs[0]
}

fn fly(test: &mut TestClient, tick: u64) -> Option<Flight> {
    fly_all(&mut test.world, tick);
    pigeon(test).flight()
}

#[test]
fn a_free_pigeon_flies_a_penned_one_walks() {
    let mut test = beside_a_mob(CreatureKind::Pigeon, 2);
    let mob = pigeon(&mut test);
    assert_eq!(mob.flight(), Some(Flight::Landed));
    assert_eq!(mob.mover().1, Footing::Flies);
    mob.penned = true;
    assert_eq!(mob.mover().1, Footing::Walks);
    assert_eq!(Wings::of(CreatureKind::Pigeon, true, mob.spot), None);
    // A chicken never flies.
    assert_eq!(Wings::of(CreatureKind::Chicken, false, mob.spot), None);
}

#[test]
fn a_flyer_rises_to_travel_swoops_to_fight_and_lands_to_rest() {
    let mut test = beside_a_mob(CreatureKind::Pigeon, 2);
    let start = test.world.action_clock.ticks() + 1_000;
    // Moving, it is up.
    let at = pigeon(&mut test).position;
    pigeon(&mut test).put((at.0 + 1, at.1));
    assert_eq!(fly(&mut test, start), Some(Flight::High));
    // Still a while, it lands.
    assert_eq!(fly(&mut test, start + 1), Some(Flight::High));
    assert_eq!(
        fly(&mut test, start + LAND_AFTER_TICKS),
        Some(Flight::Landed)
    );
    // After someone, it comes low.
    let player = test.client.entity_id();
    pigeon(&mut test).target = Some(player);
    pigeon(&mut test).put(at);
    assert_eq!(
        fly(&mut test, start + LAND_AFTER_TICKS + 1),
        Some(Flight::Low)
    );
}

#[test]
fn players_are_told_how_high_a_flyer_is() {
    let mut test = beside_a_mob(CreatureKind::Pigeon, 2);
    let seen = test.send(&[]);
    let id = pigeon(&mut test).id;
    let looked = seen.iter().find_map(|message| match message {
        ServerMessage::EntitySeen(look) if look.id == id => Some(look.flight),
        _ => None,
    });
    // (Already seen on arriving, or now.)
    assert!(looked.is_none_or(|flight| flight == Some(Flight::Landed)));
    pigeon(&mut test).wings.as_mut().unwrap().now = Flight::High;
    let told = test.send(&[]);
    assert!(told.contains(&ServerMessage::Flight(id, Some(Flight::High))));
    // Told once.
    assert!(
        !test
            .send(&[])
            .iter()
            .any(|m| matches!(m, ServerMessage::Flight(..)))
    );
}

#[test]
fn blows_reach_a_flyer_only_low_or_landed() {
    use shared::combat::{Body, in_reach};
    let test = beside_a_mob(CreatureKind::Pigeon, 1);
    let population = test.world.populations.0.values().next().unwrap();
    let mob = &population.mobs[0];
    let me = test.client.visit.as_ref().unwrap().spot();
    let me = Body::on(population.relief(), me, shared::creature::Size::Medium);
    let at = Body::on(population.relief(), mob.spot, mob.size());
    let level = &population.level;
    assert!(in_reach(level, &me, 0, &at.flying(Some(Flight::Landed))));
    assert!(in_reach(level, &me, 0, &at.flying(Some(Flight::Low))));
    assert!(!in_reach(level, &me, 0, &at.flying(Some(Flight::High))));
    // Nor does it strike from up there.
    assert!(!in_reach(level, &at.flying(Some(Flight::High)), 0, &me));
}
