use super::*;
use crate::poi::{ChunkPos, Poi, PoiKind, within_squared};
use crate::rng::Seed;

fn poi_at(x: i64, y: i64) -> Poi {
    Poi {
        kind: PoiKind::Castle,
        chunk: ChunkPos { x: 0, y: 0 },
        x,
        y,
        seed: Seed::new(1),
        desert: false,
        roster: crate::mob::Roster::EVERY,
    }
}

#[test]
fn searching_finds_pois_about_eleven_points_off() {
    let width = 1_000;
    let reach = find_reach_squared(true);
    assert!(within_squared(&poi_at(11, 0), (0, 0), reach, width));
    assert!(within_squared(&poi_at(8, 8), (0, 0), reach, width));
    assert!(!within_squared(&poi_at(12, 0), (0, 0), reach, width));
    // Walking past reaches 8.
    let walking = find_reach_squared(false);
    assert!(within_squared(&poi_at(8, 0), (0, 0), walking, width));
    assert!(!within_squared(&poi_at(9, 0), (0, 0), walking, width));
}

#[test]
fn door_chances_are_the_owners_numbers() {
    assert_eq!(door_chance_per_mille(true, 100, 0), 50);
    assert_eq!(door_chance_per_mille(false, 100, 0), 5);
}

#[test]
fn door_chances_scale_by_perception_and_observation() {
    assert_eq!(door_chance_per_mille(true, 200, 0), 100);
    assert_eq!(door_chance_per_mille(true, 50, 0), 25);
    assert_eq!(door_chance_per_mille(true, 100, FULL), 75);
    assert_eq!(door_chance_per_mille(true, 100, FULL / 2), 62);
    // More than full Observation counts as full.
    assert_eq!(door_chance_per_mille(true, 100, FULL * 3), 75);
    assert_eq!(door_chance_per_mille(false, 200, FULL), 15);
    assert_eq!(door_chance_per_mille(true, 0, FULL), 0);
}

#[test]
fn door_chances_are_capped() {
    assert_eq!(door_chance_per_mille(true, 2_000, FULL), MOST_PER_MILLE);
}

#[test]
fn finding_a_door_comes_about_as_often_as_its_chance() {
    let who = Id::for_test(0x1234_5678_9abc_def0_1122_3344_5566_7788);
    let found = (0..10_000)
        .filter(|&second| finds_door(who, 0, (3, 4), second, 50))
        .count();
    assert!((400..600).contains(&found), "{found}");
    // The same second rolls the same.
    assert_eq!(
        finds_door(who, 0, (3, 4), 17, 50),
        finds_door(who, 0, (3, 4), 17, 50)
    );
    assert!(!(0..1000).any(|second| finds_door(who, 0, (3, 4), second, 0)));
    assert!((0..1000).all(|second| finds_door(who, 0, (3, 4), second, 1000)));
}

#[test]
fn searching_steps_on_the_world_map_take_twice_as_long() {
    use crate::movement::searching_step_time;
    assert_eq!(searching_step_time(300, true), 600);
    assert_eq!(searching_step_time(300, false), 300);
}
