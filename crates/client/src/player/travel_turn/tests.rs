use super::*;

#[test]
fn a_half_turn_waits_half_a_turn_at_the_model_speed() {
    let wait = turn_wait(Heading::EAST, Heading::WEST, false);
    let expected = std::f64::consts::PI / f64::from(MODEL_TURN_SPEED);
    assert!((wait - expected).abs() < 1e-6, "{wait}");
}

#[test]
fn no_wait_facing_the_same_way_or_with_reduce_motion() {
    assert_eq!(turn_wait(Heading::NORTH, Heading::NORTH, false), 0.0);
    assert_eq!(turn_wait(Heading::EAST, Heading::WEST, true), 0.0);
}

#[test]
fn steps_face_their_own_direction() {
    assert_eq!(step_heading((3, 3), (4, 3)), Some(Heading::EAST));
    assert_eq!(step_heading((3, 3), (3, 2)), Some(Heading::NORTH));
    assert_eq!(step_heading((3, 3), (3, 3)), None);
}

#[test]
fn the_first_step_skips_where_they_stand() {
    let route = [(0, 0), (1, 1), (2, 1)];
    assert_eq!(first_step(&route, (0, 0)), Some((1, 1)));
    assert_eq!(first_step(&[(0, 0)], (0, 0)), None);
}
