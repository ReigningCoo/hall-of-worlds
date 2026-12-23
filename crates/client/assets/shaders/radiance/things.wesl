// What a scene pixel's alpha says (`radiance/areas.rs`, `radiance/blockers.rs`):
// 0 open floor under a roof, 0.25 under the sky, 0.6 a thing standing under a
// roof (a trunk, a barrel, tall furniture), 0.8 one under the sky, 1 a wall
// or a light. Over 0.5 blocks.

// Whether a thing stands there, which a probe may be inside of.
fn is_thing(alpha: f32) -> bool {
    return alpha > 0.5 && alpha < 0.9;
}

// Whether it is under the sky, a thing standing there or not.
fn has_sky(alpha: f32) -> bool {
    return (alpha > 0.1 && alpha <= 0.5) || (alpha > 0.7 && alpha < 0.9);
}
