use super::*;

const FIELD: f32 = 20.0 * std::f32::consts::PI / 180.0;

fn camera(pitch: f32, distance: f32) -> Transform {
    let pitch = pitch.to_radians();
    let at = Vec3::new(0.0, pitch.sin(), pitch.cos()) * distance;
    Transform::from_translation(at).looking_at(Vec3::ZERO, Vec3::Y)
}

#[test]
fn the_ground_in_the_middle_is_covered_at_any_tilt_and_zoom() {
    for pitch in [10.0, 34.0, 60.0, 85.0] {
        for distance in [110.0, 330.0, 700.0, 1100.0] {
            let (near, far) = seen(&camera(pitch, distance), FIELD, 0.0);
            assert!(near < distance && distance < far, "{pitch} {distance}");
        }
    }
}

#[test]
fn looking_low_it_ends_before_the_horizon() {
    // Past the middle of the view, 1100 away, but not the 3300 drawn.
    let (_, far) = seen(&camera(10.0, 1100.0), FIELD, 0.0);
    assert!((1100.0..1800.0).contains(&far), "{far}");
}

#[test]
fn a_small_move_leaves_it_alone() {
    let one = seen(&camera(50.0, 700.0), FIELD, 0.0);
    let other = seen(&camera(50.0, 700.5), FIELD, 0.0);
    assert_eq!(one, other);
}
