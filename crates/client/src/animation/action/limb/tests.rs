use super::*;

const DOWN: Vec3 = Vec3::NEG_Y;

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn a_limb_raised_a_quarter_turn_points_ahead_and_a_half_turn_up() {
    let ahead = aim(Side::Right, std::f32::consts::FRAC_PI_2, 0.0) * DOWN;
    assert!(close(ahead, Vec3::Z), "{ahead}");
    let up = aim(Side::Left, std::f32::consts::PI, 0.0) * DOWN;
    assert!(close(up, Vec3::Y), "{up}");
}

#[test]
fn swinging_out_goes_to_the_limbs_own_side() {
    let quarter = std::f32::consts::FRAC_PI_2;
    assert!(close(aim(Side::Left, quarter, quarter) * DOWN, Vec3::X));
    assert!(close(
        aim(Side::Right, quarter, quarter) * DOWN,
        Vec3::NEG_X
    ));
}

#[test]
fn twisting_brings_that_sides_shoulder_forwards() {
    let right_shoulder = Vec3::NEG_X;
    assert!((trunk(Side::Right, 0.5, 0.0) * right_shoulder).z > 0.3);
    let left_shoulder = Vec3::X;
    assert!((trunk(Side::Left, 0.5, 0.0) * left_shoulder).z > 0.3);
    // Leaning forwards takes the top of the trunk ahead.
    assert!((trunk(Side::Left, 0.0, 0.3) * Vec3::Y).z > 0.2);
}
