use super::*;

#[test]
fn lights_past_the_most_are_left_out() {
    let lights: Vec<Moving> = (0..20)
        .map(|i| (Vec2::splat(i as f32), Vec3::ONE, 6))
        .collect();
    let params = DirectParams::new(&lights, 0.25, 32);
    assert_eq!(params.count.x, MOST_DIRECT as f32);
    assert_eq!(params.places[15].x, 15.0);
}

#[test]
fn a_light_gives_its_strength_at_its_reach() {
    let params = DirectParams::new(&[(Vec2::ZERO, Vec3::ONE, 6)], 0.25, 32);
    // The shader divides by the distance in world units.
    let at_reach = params.glows[0].x / (6.0 * CELL_SIZE);
    assert!((at_reach - 0.25).abs() < 1e-5);
}
