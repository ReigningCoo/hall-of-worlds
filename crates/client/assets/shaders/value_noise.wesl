// Smooth value noise for stone (`gate_stone.wesl`, `burn.wesl`): the same on
// every screen, with no seams.

// A well-mixed whole number from one (PCG).
fn mix_bits(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A number from 0 to 1 for a whole point. By whole numbers, as fractions round
// differently for the squares either side of a point and leave seams.
fn hash(p: vec2<i32>) -> f32 {
    let q = bitcast<vec2<u32>>(p);
    return f32(mix_bits(q.x ^ mix_bits(q.y)) & 0xffffffu) / 16777216.0;
}

// Smooth value noise, 0 to 1.
fn noise(p: vec2<f32>) -> f32 {
    let i = vec2<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2<i32>(1, 0));
    let c = hash(i + vec2<i32>(0, 1));
    let d = hash(i + vec2<i32>(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amplitude = 0.5;
    var q = p;
    for (var i = 0; i < 4; i++) {
        sum += amplitude * noise(q);
        // Turned each time, so no straight lines show along the noise's grid.
        q = vec2<f32>(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y) * 2.03 + vec2<f32>(3.1, 1.7);
        amplitude *= 0.5;
    }
    return sum / 0.9375;
}
