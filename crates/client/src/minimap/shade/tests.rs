use super::*;

/// The grid as it is with north up, a unit a pixel.
const NORTH_UP: ((f64, f64), (f64, f64)) = ((1.0, 0.0), (0.0, 1.0));

fn brightness(colour: [u8; 3]) -> u32 {
    colour.iter().map(|&channel| u32::from(channel)).sum()
}

#[test]
fn flat_ground_keeps_its_colour_exactly() {
    let light = Light::for_view(NORTH_UP.0, NORTH_UP.1);
    for colour in [[0, 0, 0], [12, 140, 77], [255, 255, 255]] {
        assert_eq!(light.shade(colour, [0.0, 0.0]), colour);
    }
}

#[test]
fn the_side_facing_the_light_is_lighter_and_the_far_side_darker() {
    let light = Light::for_view(NORTH_UP.0, NORTH_UP.1);
    let colour = [100, 120, 80];
    // Rising to the south-east faces the top-left light.
    let lit = light.shade(colour, [0.5, 0.5]);
    // Rising to the north-west faces away from it.
    let dark = light.shade(colour, [-0.5, -0.5]);
    assert!(brightness(lit) > brightness(colour));
    assert!(brightness(dark) < brightness(colour));
}

#[test]
fn shading_stays_within_its_limits() {
    let light = Light::for_view(NORTH_UP.0, NORTH_UP.1);
    let colour = [200, 200, 200];
    let lit = light.shade(colour, [1000.0, 1000.0]);
    let dark = light.shade(colour, [-1000.0, -1000.0]);
    assert!(f32::from(lit[0]) <= 200.0 * (1.0 + HIGHLIGHT) + 1.0);
    assert!(f32::from(dark[0]) >= 200.0 * (1.0 - SHADOW) - 1.0);
}

#[test]
fn the_same_side_of_the_screen_is_lit_however_the_map_is_turned() {
    let colour = [100, 120, 80];
    for turn in 0..16 {
        let angle = f64::from(turn) * std::f64::consts::TAU / 16.0;
        let (sin, cos) = angle.sin_cos();
        // A pixel right and a pixel down, turned, and two grid units a pixel.
        let across = (2.0 * cos, 2.0 * sin);
        let along = (-2.0 * sin, 2.0 * cos);
        let light = Light::for_view(across, along);
        // Ground rising towards the screen's bottom-right, in grid units.
        let away = (across.0 + along.0, across.1 + along.1);
        let length = away.0.hypot(away.1) as f32;
        let uphill = [away.0 as f32 / length, away.1 as f32 / length];
        assert!(brightness(light.shade(colour, uphill)) > brightness(colour));
        let downhill = [-uphill[0], -uphill[1]];
        assert!(brightness(light.shade(colour, downhill)) < brightness(colour));
    }
}
