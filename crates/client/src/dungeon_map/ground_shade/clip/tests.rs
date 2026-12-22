use bevy::prelude::*;

use super::{area, clip};

fn square(low: f32, high: f32) -> [Vec2; 4] {
    [(low, low), (high, low), (high, high), (low, high)].map(Vec2::from)
}

#[test]
fn keeps_what_overlaps_and_nothing_else() {
    let kept = clip(&square(0.0, 2.0), &square(1.0, 3.0));
    assert!((area(&kept).abs() - 1.0).abs() < 1e-5);
    for corner in kept {
        assert!(corner.min_element() >= 1.0 && corner.max_element() <= 2.0);
    }
    // Whole inside, apart, and only touching.
    assert_eq!(clip(&square(1.0, 2.0), &square(0.0, 3.0)).len(), 4);
    assert!(clip(&square(0.0, 1.0), &square(2.0, 3.0)).is_empty());
    assert!(clip(&square(0.0, 1.0), &square(1.0, 2.0)).is_empty());
}

/// Whichever way round the cutting shape's corners run.
#[test]
fn either_way_round() {
    let mut inside = square(1.0, 3.0);
    inside.reverse();
    let kept = clip(&square(0.0, 2.0), &inside);
    assert!((area(&kept).abs() - 1.0).abs() < 1e-5);
}
