use super::*;

#[test]
fn a_wider_disc_gives_the_same_light_round_it() {
    // What reaches d cells away: the glow × the share of rays the disc fills.
    let at = |cells: f32, d: f32| disc_gain(6, cells) * cells / (std::f32::consts::PI * d);
    for cells in [0.2, 0.4, 0.6, 0.8] {
        assert!((at(cells, 6.0) - 1.0).abs() < 1e-5);
        assert!((at(cells, 3.0) - at(0.2, 3.0)).abs() < 1e-5);
    }
}

/// A black disc would be a wall in the scene: at night a stair open to the sky
/// must not wall in whoever stands on it.
#[test]
fn a_light_with_no_colour_gets_no_disc() {
    assert_eq!(glow_in_scene(Vec3::ZERO, 6, 0.4, 1.0), None);
    assert_eq!(glow_in_scene(Vec3::splat(1e-5), 6, 0.4, 1.0), None);
    // Moonlight, and Darkvision's dim grey, still glow.
    assert!(glow_in_scene(Vec3::splat(0.02), 6, 0.4, 1.0).is_some());
    assert!(glow_in_scene(DARKVISION_LIGHT, 6, 0.6, 1.0).is_some());
}
