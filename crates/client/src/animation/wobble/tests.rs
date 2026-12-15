use super::*;

#[test]
fn squashing_keeps_the_bulk() {
    for share in [-0.3, -0.1, 0.0, 0.1, 0.3] {
        let scale = squash(share);
        let bulk = scale.x * scale.y * scale.z;
        assert!((bulk - 1.0).abs() < 1e-4, "{share}: {bulk}");
    }
    assert!(squash(0.1).y > 1.0 && squash(0.1).x < 1.0);
    assert_eq!(squash(0.0), Vec3::ONE);
}

#[test]
fn a_still_walker_frozen_is_still() {
    let walker = Walker::new(0.0);
    assert_eq!(wobble(&walker, 3.0, false), Vec3::ONE);
}

#[test]
fn moving_it_slumps_and_rises_once_a_stride() {
    let mut walker = Walker::new(0.0);
    walker.moving = 1.0;
    walker.phase = 0.25;
    assert!(wobble(&walker, 0.0, false).y > 1.1);
    walker.phase = 0.75;
    assert!(wobble(&walker, 0.0, false).y < 0.9);
}
