use bevy::prelude::*;
use shared::dark_gate::{FULL_RECOVERY, GateState};
use shared::hall::{CODE_LENGTH, GateCode, GatePlace};
use shared::protocol::ChosenGate;
use shared::rune::KnownRunes;

use super::look::aim;
use super::shape::Shape;
use super::wedge::{BACK, FRONT, Front, HEIGHT};
use super::{hands, ring, runes, wedge};

/// Everything on the front, in its own coordinates.
fn on_front(shape: &Shape) -> Vec<Vec2> {
    let front = Front::new();
    let (foot, up) = (front.at(Vec2::ZERO, 0.0), front.at(Vec2::Y, 0.0));
    (shape.corners().iter())
        .map(|&corner| Vec2::new(corner.x, (corner - foot).dot(up - foot)))
        .collect()
}

fn bounds(spots: &[Vec2]) -> Rect {
    let low = spots.iter().copied().reduce(Vec2::min).unwrap();
    let high = spots.iter().copied().reduce(Vec2::max).unwrap();
    Rect::from_corners(low, high)
}

#[test]
fn it_is_a_wedge_wider_than_deep_leaning_inwards_all_round() {
    let mut shape = Shape::default();
    wedge::stone(&mut shape);
    let row = |high: bool| {
        let corners = shape.corners().iter();
        let row: Vec<Vec2> = corners
            .filter(|corner| (corner.y > HEIGHT / 2.0) == high)
            .map(|corner| corner.xz())
            .collect();
        bounds(&row)
    };
    let (foot, top) = (row(false), row(true));
    assert!(foot.width() > 2.0 * foot.height());
    assert!(foot.min.x < top.min.x && top.max.x < foot.max.x);
    assert!(foot.min.y < top.min.y && top.max.y < foot.max.y);
    assert!(foot.min.y >= BACK && foot.max.y <= FRONT);
    // It stands on its own cells, and out no further than it blocks.
    assert!(foot.width() < f32::from(shared::furniture::ASTROLABE_LENGTH));
    let blocks = 0.5 - shared::clearance::FURNITURE_FRONT as f32 / 240.0;
    assert_eq!(FRONT, blocks);
}

#[test]
fn everything_on_its_front_fits_and_nothing_overlaps() {
    let front = Front::new();
    let code = GateCode([0; CODE_LENGTH]);
    let widest = (0..32)
        .map(|rune| GateCode([rune; CODE_LENGTH]))
        .chain([code])
        .map(|code| bounds(&on_front(&runes::build(code, KnownRunes::default()))))
        .reduce(|all, one| all.union(one))
        .unwrap();
    let mut shape = Shape::default();
    hands::build(&mut shape);
    let (left, right): (Vec<Vec2>, Vec<Vec2>) =
        (on_front(&shape).into_iter()).partition(|spot| spot.x < 0.0);
    let mut shape = Shape::default();
    ring::build(&mut shape);
    let all = [
        widest,
        bounds(&left),
        bounds(&right),
        bounds(&on_front(&shape)),
    ];
    for (i, part) in all.iter().enumerate() {
        assert!(
            part.min.y > 0.02 && part.max.y < front.length() - 0.02,
            "{i} {part:?}"
        );
        let half = part.min.x.abs().max(part.max.x);
        assert!(half < front.half_width(part.max.y) - 0.02, "{i} {part:?}");
        for other in &all[i + 1..] {
            assert!(part.intersect(*other).is_empty(), "{part:?} {other:?}");
        }
    }
}

#[test]
fn a_rune_not_known_is_drawn_hollow() {
    let code = GatePlace::from_number(7).code();
    let mut known = KnownRunes::default();
    let none = runes::build(code, known);
    known.learn(code.0[0]);
    let one = runes::build(code, known);
    // The same strokes, their middles narrower where it is only cut.
    assert_eq!(none.corners().len(), one.corners().len());
    assert_ne!(none.corners(), one.corners());
}

#[test]
fn how_broken_the_crystal_looks() {
    let gate = |state, open| ChosenGate {
        place: 1,
        state,
        open,
    };
    assert_eq!(aim(&gate(GateState::Working, true), false), (0.0, 0.0));
    assert_eq!(aim(&gate(GateState::Dark, false), false), (1.0, 1.0));
    // To someone who has won, a clear planet in a cracked crystal.
    assert_eq!(aim(&gate(GateState::Dark, true), true), (0.0, 1.0));
    let half = GateState::Recovering {
        share: FULL_RECOVERY / 2,
    };
    assert_eq!(aim(&gate(half, true), false), (0.5, 0.5));
    assert_eq!(aim(&gate(half, true), true), (0.0, 0.5));
}
