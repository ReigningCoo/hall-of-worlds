use shared::combat::{Shot, Split};
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::protocol::{ServerMessage, ShotNews};
use shared::ranged::Flight;
use shared::spot::Spot;

use crate::connections::cast::seen::tests::in_a_castle;
use crate::connections::combat::shoot::{TrapShot, fly_mob_shots, loose_trap_shot};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// What the player is told of an arrow someone else looses `from` one place
/// `to` another: how often it flew and landed.
fn told(test: &mut TestClient, from: Spot, to: Spot) -> (usize, usize) {
    let place = test.client.visit.as_ref().unwrap().population();
    // Nobody in the way.
    let population = test.world.populations.0.get_mut(&place).unwrap();
    population.mobs.clear();
    while test.end.receive().unwrap().is_some() {}
    let shot = TrapShot {
        by: Id::for_test(77),
        item: Item::new(new_id(), ItemKind::Arrow),
        flight: Flight::straight(from, to, 0, 24_000),
        shot: Shot {
            harm: 1,
            split: Split::new(0, 1000, 0),
            skill: None,
            fire: 0,
            hardness: 100,
        },
    };
    loose_trap_shot(&mut test.world, place, shot);
    for _ in 0..200 {
        test.world.action_clock.advance(1);
        fly_mob_shots(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    let (mut flew, mut landed) = (0, 0);
    while let Some(message) = test.end.receive().unwrap() {
        match message {
            ServerMessage::Shot(ShotNews::Flying { .. }) => flew += 1,
            ServerMessage::Shot(ShotNews::Landed { .. }) => landed += 1,
            _ => {}
        }
    }
    (flew, landed)
}

#[test]
fn a_shot_out_of_sight_is_not_told() {
    let (mut test, _, hidden) = in_a_castle();
    assert_eq!(told(&mut test, hidden, hidden), (0, 0));
}

#[test]
fn one_seen_on_some_of_its_way_is_told_until_it_lands_out_of_sight() {
    let (mut test, here, hidden) = in_a_castle();
    // From beside the player, not through them.
    let visit = test.client.visit.as_mut().unwrap();
    let (x, y) = here.cell();
    let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .map(|(dx, dy)| (x + dx, y + dy))
        .into_iter()
        .filter(|&(x, y)| visit.can_see(x, y))
        .map(Spot::middle_of)
        .min_by_key(|spot| spot.distance(hidden))
        .expect("an open cell beside them");
    assert_eq!(told(&mut test, beside, hidden), (1, 1));
}
