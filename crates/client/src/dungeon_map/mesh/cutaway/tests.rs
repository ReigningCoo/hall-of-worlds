use super::*;

/// The camera to the south of the player, as it starts.
const SOUTH: Vec2 = Vec2::new(0.0, 1.0);

#[test]
fn walls_near_the_player_towards_the_camera_are_stubs() {
    assert_eq!(cut_height((0, 0), (0, 1), SOUTH), Some(STUB_HEIGHT));
    assert_eq!(cut_height((0, 0), (0, 2), SOUTH), Some(STUB_HEIGHT));
    // Within the cone: 1 across, 2 towards is about 27° off the line.
    assert_eq!(cut_height((0, 0), (1, 2), SOUTH), Some(STUB_HEIGHT));
}

#[test]
fn walls_far_away_stand_whole() {
    assert_eq!(cut_height((0, 0), (0, 4), SOUTH), None);
    assert_eq!(cut_height((3, 3), (3, 20), SOUTH), None);
}

#[test]
fn walls_off_to_the_side_stand_whole() {
    assert_eq!(cut_height((0, 0), (1, 0), SOUTH), None);
    assert_eq!(cut_height((0, 0), (2, 1), SOUTH), None);
    assert_eq!(cut_height((0, 0), (0, -1), SOUTH), None);
    // Turned so the camera is east: the same wall is now towards it.
    assert_eq!(
        cut_height((0, 0), (1, 0), Vec2::new(1.0, 0.0)),
        Some(STUB_HEIGHT)
    );
}

#[test]
fn walls_rise_steadily_between() {
    let heights: Vec<f32> = (0..6)
        .map(|y| cut_height((0, 0), (0, y), SOUTH).unwrap_or(WALL_HEIGHT))
        .skip(1)
        .collect();
    assert!(heights.windows(2).all(|pair| pair[1] >= pair[0]));
    let between = cut_height((0, 0), (0, 3), SOUTH).unwrap();
    assert!(between > STUB_HEIGHT && between < WALL_HEIGHT);
}

#[test]
fn walls_rise_at_the_edge_of_the_cone() {
    // 35° off the line, close by.
    let toward = Vec2::new(35f32.to_radians().sin(), 35f32.to_radians().cos());
    let between = cut_height((0, 0), (0, 1), toward).unwrap();
    assert!(between > STUB_HEIGHT && between < WALL_HEIGHT);
}

#[test]
fn straight_overhead_only_distance_counts() {
    assert_eq!(cut_height((0, 0), (1, 0), Vec2::ZERO), Some(STUB_HEIGHT));
}
