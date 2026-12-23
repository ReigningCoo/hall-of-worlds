use bevy::prelude::*;

use super::squares_corners;

#[test]
fn the_ground_under_a_ring_is_whole_squares_facing_up() {
    let (middle, reach) = (Vec2::new(3.5, -2.25), 2.0);
    let corners: Vec<Vec2> = squares_corners(middle, reach).collect();
    let areas: Vec<f32> = (corners.chunks(3))
        // Up is +Y with x east and y (3D z) south.
        .map(|c| -(c[1] - c[0]).perp_dot(c[2] - c[0]) / 2.0)
        .collect();
    assert!(areas.iter().all(|&area| area > 0.0), "{areas:?}");
    // From (1, -5) to (6, 0).
    assert_eq!(areas.iter().sum::<f32>(), 25.0);
}
