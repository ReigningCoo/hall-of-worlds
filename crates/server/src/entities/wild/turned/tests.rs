use shared::protocol::ClientMessage;

use super::super::tests::{areas_tick, exploring};
use super::*;
use crate::entities::Doing;

#[test]
fn a_block_is_counted_the_near_way_round() {
    let width = 100 * BLOCK_SIZE;
    let last = BlockPos { x: 99, y: 0 };
    assert_eq!(shift_of(last, 5, width), -width, "just west of the seam");
    assert_eq!(shift_of(last, width - 5, width), 0);
    let first = BlockPos { x: 0, y: 0 };
    assert_eq!(shift_of(first, width - 5, width), width);
    assert_eq!(shift_of(first, 5, width), 0);
}

/// Mobs kept by an area counting from the seam's other side stand, live and
/// make for the same places in the next one's numbers.
#[test]
fn mobs_kept_past_the_seam_come_back_where_they_stood() {
    let mut test = exploring();
    test.send(&[ClientMessage::Up]);
    areas_tick(&mut test);
    let places = |mobs: Vec<&Mob>| {
        let mut places: Vec<_> = (mobs.into_iter())
            .map(|mob| (mob.id, mob.position, mob.spot, mob.home, mob.doing))
            .collect();
        places.sort_by_key(|place| place.0);
        places
    };
    let width = test.world.wilderness.wild.width();
    let kept = &mut test.world.wilderness.areas.kept;
    assert!(!kept.is_empty());
    // Each on its way to look at something where it stands.
    for mob in kept.values_mut().flat_map(|(mobs, _)| mobs) {
        mob.doing = Doing::Investigating {
            at: mob.position,
            since: 0,
            looking: None,
        };
    }
    let before = places(kept.values().flat_map(|(mobs, _)| mobs).collect());
    // As if their area had been on the far side of the seam.
    for (&block, (mobs, _)) in kept.iter_mut() {
        for mob in mobs {
            let x = mob.position.0 + width;
            mob.turn_to(block, x, width);
            assert_eq!(mob.position.0, x);
        }
    }
    test.send(&[ClientMessage::Down]);
    areas_tick(&mut test);
    let place = test.client.visit.as_ref().unwrap().population();
    let population = &test.world.populations.0[&place];
    assert_eq!(places(population.mobs.iter().collect()), before);
    let level = &population.level;
    assert!((population.mobs.iter()).all(|mob| level.contains(mob.position.0, mob.position.1)));
}
