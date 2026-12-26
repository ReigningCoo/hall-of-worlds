use bevy::ecs::system::RunSystemOnce;
use shared::creature::Size;
use shared::dungeon::Cell;

use super::*;

/// Units a second walked on flat ground at the normal speed.
const FLAT: f64 = shared::energy::SITE_CELLS_PER_SECOND * shared::spot::CELL_SPAN as f64;

/// A floor room from `(-r, -r)` to `(r, r)`, walled round.
fn room(r: i64) -> Level {
    let mut level = Level::new(-r - 1, -r - 1, 2 * r + 3, 2 * r + 3);
    for y in -r..=r {
        for x in -r..=r {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

/// Follows a route two cells east with `distance` to go on ground
/// `slowness` times as slow as flat, returning whether it arrived and where
/// the player is.
fn follow(distance: f64, slowness: f64) -> (bool, Spot) {
    let mut world = World::new();
    world.init_resource::<Messages<AskDoor>>();
    let system = move |mut asks: MessageWriter<AskDoor>| {
        let level = room(4);
        let walker = Walker {
            level: &level,
            size: Size::Medium,
            footing: shared::clearance::Footing::Walks,
            others: &[],
            squeezes: true,
        };
        let start = Spot::middle_of((-1, 0));
        let mut travel = Travel {
            stride: Stride::at(start),
            route_arrives: true,
            ..default()
        };
        travel.spots.push_back(Spot::middle_of((1, 0)));
        let mut moves = Vec::new();
        let slow = |_, _, _| slowness;
        let arrived = follow_route(
            &mut travel,
            &walker,
            (distance, FLAT),
            slow,
            &mut moves,
            &mut asks,
        );
        (arrived, travel.stride.at)
    };
    world.run_system_once(system).unwrap()
}

#[test]
fn a_long_enough_walk_arrives() {
    let (arrived, at) = follow(2000.0, 1.0);
    assert!(arrived);
    assert_eq!(at, Spot::middle_of((1, 0)));
}

/// A leftover too small to walk once divided by the ground's slowness used to
/// loop for ever (the client froze).
#[test]
fn a_leftover_too_small_to_walk_stops() {
    let smallest = f64::from_bits(1);
    let (arrived, at) = follow(smallest, 3.0);
    assert!(!arrived);
    assert_eq!(at, Spot::middle_of((-1, 0)));
}

#[test]
fn a_distance_that_is_not_a_number_stops() {
    let (arrived, _) = follow(f64::NAN, 1.0);
    assert!(!arrived);
}

#[test]
fn an_endless_distance_stops() {
    let (arrived, _) = follow(f64::INFINITY, 1.0);
    assert!(!arrived);
}

/// A grass field from `(-r, -r)` to `(r, r)` with a tree at `(0, 0)`.
fn field_with_a_tree(r: i64) -> Level {
    let mut level = Level::new(-r - 1, -r - 1, 2 * r + 3, 2 * r + 3);
    for y in -r..=r {
        for x in -r..=r {
            level.set(x, y, Cell::Grass);
        }
    }
    level.set(0, 0, Cell::Tree);
    level
}

/// Finds a route from `from` to cell `goal` and follows it a frame's walk
/// at a time, asking for it again whenever the player is inside the tree's
/// cell (as a new click, or someone in the way, would). Whether it arrived.
fn journey_past_the_tree(from: Spot, goal: (i64, i64)) -> bool {
    use super::super::level_route::level_route;
    let mut world = World::new();
    world.init_resource::<Messages<AskDoor>>();
    let system = move |mut asks: MessageWriter<AskDoor>| {
        let level = field_with_a_tree(4);
        let walker = Walker {
            level: &level,
            size: Size::Medium,
            footing: shared::clearance::Footing::Walks,
            others: &[],
            squeezes: true,
        };
        let mut travel = Travel {
            stride: Stride::at(from),
            asked: true,
            ..default()
        };
        for _frame in 0..500 {
            if travel.asked {
                travel.asked = false;
                travel.stride.finish();
                let at = (travel.stride.at, Size::Medium);
                let ground = (None, shared::movement::Gait::default());
                let path = level_route(
                    &level,
                    ground,
                    at,
                    goal,
                    (&[], &Default::default()),
                    |_, _| true,
                );
                travel.route_arrives = path.reached;
                travel.spots = path.spots.into_iter().skip(1).collect();
                if travel.spots.is_empty() {
                    return path.reached;
                }
            }
            let mut moves = Vec::new();
            let slow = |_, _, _| 1.0;
            if follow_route(
                &mut travel,
                &walker,
                (30.0, FLAT),
                slow,
                &mut moves,
                &mut asks,
            ) {
                return true;
            }
            for (a, b) in moves {
                assert!(walker.walks(a, b), "{a:?} to {b:?}");
            }
            if travel.stride.at.cell() == (0, 0) {
                travel.asked = true;
            }
        }
        false
    };
    world.run_system_once(system).unwrap()
}

/// Owner's report (2026-12-01): a journey asked again with the player's
/// middle inside a tree's cell, beside the trunk, found no route and ended
/// there, and every click after it failed too.
#[test]
fn a_journey_asked_again_beside_a_trunk_carries_on() {
    let beside = Spot::middle_of((0, 0)).offset(-115, -14);
    assert!(journey_past_the_tree(beside, (3, 0)));
    assert!(journey_past_the_tree(beside, (3, 2)));
    assert!(journey_past_the_tree(beside, (-3, 1)));
}

#[test]
fn journeys_past_a_tree_arrive() {
    for (from, goal) in [
        ((-3, 0), (3, 0)),
        ((3, 0), (-3, 0)),
        ((-3, -1), (3, 1)),
        ((-2, -3), (2, 3)),
        ((0, -3), (0, 3)),
    ] {
        assert!(
            journey_past_the_tree(Spot::middle_of(from).offset(37, -21), goal),
            "{from:?} to {goal:?}"
        );
    }
}
