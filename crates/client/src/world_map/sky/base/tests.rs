use super::*;

#[test]
fn alpha_steps_round_down_and_stop_at_the_ends() {
    assert_eq!(base_alpha(-5), 0);
    assert_eq!(base_alpha(0), 0);
    assert_eq!(base_alpha(BASE_STEP * 7 + 3), 7);
    assert_eq!(base_alpha(1_000_000), 255);
}

#[test]
fn the_shaders_span_matches_the_alpha_steps() {
    // An alpha of 255 is `BASE_SPAN` drawn units above the sea.
    let top = f64::from(255 * BASE_STEP) / METRES_PER_UNIT;
    assert_eq!(top as f32 * HEIGHT_SCALE, BASE_SPAN);
}
