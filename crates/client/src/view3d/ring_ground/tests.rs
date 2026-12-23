use bevy::prelude::*;

use super::{cell_corners, squares};

#[test]
fn every_cell_a_ring_reaches_is_under_it() {
    let (middle, reach) = (Vec2::new(3.4, -2.2), 0.8);
    let found: Vec<Vec2> = squares(middle, reach).collect();
    for step in 0..64 {
        let rim = middle + Vec2::from_angle(step as f32 / 10.0) * reach;
        assert!(found.contains(&rim.round()), "{rim}");
    }
}

#[test]
fn a_cells_triangles_cover_it_and_face_up() {
    let corners = cell_corners(Vec2::new(5.0, 7.0));
    let areas = corners.chunks(3).map(|c| {
        let to_3d = |at: Vec2| Vec3::new(at.x, 0.0, at.y);
        let [a, b, c] = [to_3d(c[0]), to_3d(c[1]), to_3d(c[2])];
        (b - a).cross(c - a).y / 2.0
    });
    let areas: Vec<f32> = areas.collect();
    assert!(areas.iter().all(|&area| area > 0.0), "{areas:?}");
    assert_eq!(areas.iter().sum::<f32>(), 1.0);
}
