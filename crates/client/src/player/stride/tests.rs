use bevy::math::DVec2;
use shared::clearance::check_segment;
use shared::creature::Size;
use shared::dungeon::{Cell, Level};
use shared::spot::Spot;

use super::*;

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

fn walker(level: &Level) -> Walker<'_> {
    Walker {
        level,
        size: Size::Medium,
        footing: shared::clearance::Footing::Walks,
        others: &[],
        squeezes: false,
    }
}

/// Each move starts where the last ended, is straight and legal, and crosses
/// at most one cell's edge.
fn check_chain(level: &Level, start: Spot, moves: &[(Spot, Spot)]) {
    let mut at = start;
    for &(from, to) in moves {
        assert_eq!(from, at);
        assert!(
            check_segment(level, Size::Medium, from, to).is_some(),
            "{from:?} to {to:?}"
        );
        let (a, b) = (from.cell(), to.cell());
        assert!((a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1);
        at = to;
    }
}

#[test]
fn walking_east_sends_a_move_a_cell() {
    let level = room(5);
    let start = Spot::middle_of((-3, 0));
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    let walked = stride.walk(
        &walker(&level),
        DVec2::X,
        (1200.0, LONGEST),
        None,
        &mut moves,
    );
    assert!(!walked.stuck);
    assert_eq!(stride.at, Spot::middle_of((2, 0)));
    moves.extend(stride.finish());
    check_chain(&level, start, &moves);
    assert_eq!(moves.last().map(|m| m.1), Some(Spot::middle_of((2, 0))));
    assert!(moves.len() >= 5);
}

#[test]
fn walking_into_a_wall_at_an_angle_slides_along_it() {
    let level = room(5);
    let start = Spot::middle_of((-3, -4));
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    let way = DVec2::new(1.0, -1.0).normalize();
    stride.walk(&walker(&level), way, (1000.0, LONGEST), None, &mut moves);
    moves.extend(stride.finish());
    check_chain(&level, start, &moves);
    // Along the north wall, eastwards, never into it.
    assert!(stride.at.x > start.x + 600, "{:?} {:?}", stride.at, moves);
    assert!(stride.at.y < start.y);
}

#[test]
fn walking_straight_into_a_wall_gets_stuck() {
    let level = room(2);
    let start = Spot::middle_of((0, -2));
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    let walked = stride.walk(
        &walker(&level),
        -DVec2::Y,
        (300.0, LONGEST),
        None,
        &mut moves,
    );
    assert!(walked.stuck);
    // Its middle stops at the edge of the wall's cell, and the circle stays
    // clear of the wall where it is drawn: 12 units each side of the cells'
    // middles.
    let edge = -2 * 240 - 120;
    assert_eq!(stride.at.y, edge, "{:?}", stride.at);
    let face = -3 * 240 + 12;
    assert!(stride.at.y - face >= 80, "{:?}", stride.at);
    moves.extend(stride.finish());
    check_chain(&level, start, &moves);
}

#[test]
fn a_journey_stops_exactly_on_its_point() {
    let level = room(5);
    let start = Spot::middle_of((0, 0));
    let goal = Spot::new(517, 233);
    let way = (DVec2::new(517.0, 233.0)).normalize();
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    stride.walk(
        &walker(&level),
        way,
        (5000.0, LONGEST),
        Some(goal),
        &mut moves,
    );
    assert_eq!(stride.at, goal);
    moves.extend(stride.finish());
    check_chain(&level, start, &moves);
}

#[test]
fn a_slow_walk_still_gets_somewhere() {
    let level = room(5);
    let start = Spot::middle_of((0, 0));
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    let way = DVec2::new(3.0, 1.0).normalize();
    for _ in 0..300 {
        stride.walk(&walker(&level), way, (0.4, LONGEST), None, &mut moves);
    }
    assert!(stride.at.x > 100);
}

#[test]
fn enemies_are_not_walked_into() {
    let level = room(5);
    let start = Spot::middle_of((0, 0));
    let enemy = shared::clearance::Other {
        at: Spot::middle_of((1, 0)),
        size: Size::Medium,
        crowding: shared::clearance::Crowding::Block,
    };
    let walker = Walker {
        level: &level,
        size: Size::Medium,
        footing: shared::clearance::Footing::Walks,
        others: &[enemy],
        squeezes: false,
    };
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    stride.walk(&walker, DVec2::X, (500.0, LONGEST), None, &mut moves);
    assert_eq!(stride.at.cell(), (0, 0));
    // Up to touching it.
    assert!(stride.at.x >= Spot::middle_of((1, 0)).x - 160 - 40);
}

/// An endless or NaN distance walks nothing, rather than never running out.
#[test]
fn a_distance_that_is_not_finite_walks_nothing() {
    let level = room(5);
    let start = Spot::middle_of((0, 0));
    for distance in [f64::INFINITY, f64::NAN] {
        let mut stride = Stride::at(start);
        let mut moves = Vec::new();
        let walked = stride.walk(
            &walker(&level),
            DVec2::X,
            (distance, LONGEST),
            None,
            &mut moves,
        );
        assert_eq!(walked.distance, 0.0);
        assert_eq!(stride.at, start);
        assert!(moves.is_empty());
    }
}

/// Sneaking (2 s a cell) walks on evenly, as `level_travel` paces it: no
/// move costs more than the walk may run ahead of the energy, so it never
/// stands still waiting for it.
#[test]
fn sneaking_walks_on_without_stalling() {
    use shared::energy::{ACTION_TICKS_PER_SECOND, Energy, NORMAL_SPEED, SITE_CELLS_PER_SECOND};
    let level = room(12);
    let heights = crate::common::WildCellHeights::default();
    let costs = super::super::level_costs::LevelCosts {
        level: &level,
        heights: &heights,
        relief: None,
        gait: shared::movement::Gait::default(),
        sneaking: true,
        speed: NORMAL_SPEED,
        move_cost: 1000,
        size: Size::Medium,
        others: &[],
    };
    let per_second = SITE_CELLS_PER_SECOND * CELL_SPAN as f64;
    let ahead = (AHEAD * ACTION_TICKS_PER_SECOND) as u64;
    let start = Spot::middle_of((-10, 0));
    let mut stride = Stride::at(start);
    let mut energy = Energy::default();
    let (frame, seconds) = (1.0 / 60.0, 10.0);
    let mut stalls = 0;
    for n in 0..(seconds / frame) as u64 {
        let tick = (n as f64 * frame * ACTION_TICKS_PER_SECOND) as u64;
        if energy.ready_at(tick, NORMAL_SPEED) > tick + ahead {
            stalls += 1;
            continue;
        }
        let pace = costs.pace(stride.start, stride.at, DVec2::X);
        let walk = (per_second * frame / pace, longest_move(per_second, pace));
        let mut moves = Vec::new();
        stride.walk(&walker(&level), DVec2::X, walk, None, &mut moves);
        for (from, to) in moves {
            energy.spend(tick, NORMAL_SPEED, costs.move_time(from, to));
        }
    }
    assert_eq!(stalls, 0);
    let cells = unit_distance(start, stride.at) / CELL_SPAN as f64;
    assert!((cells - 5.0).abs() < 0.5, "{cells} cells in {seconds} s");
}

#[test]
fn walking_out_of_deep_water_reaches_the_side() {
    let mut level = room(5);
    for x in -3..=3 {
        for y in -5..=5 {
            level.set(x, y, Cell::Water);
        }
    }
    let start = Spot::middle_of((0, 0)).offset(10, 7);
    let mut stride = Stride::at(start);
    let mut moves = Vec::new();
    let way = (1100.0, LONGEST);
    let walked = stride.walk(&walker(&level), DVec2::X, way, None, &mut moves);
    assert!(!walked.stuck);
    assert_eq!(stride.at.cell(), (5, 0));
    moves.extend(stride.finish());
    check_chain(&level, start, &moves);
}
