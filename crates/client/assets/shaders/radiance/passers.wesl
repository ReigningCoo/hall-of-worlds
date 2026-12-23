// Creatures in the way of moving lights and fires (`radiance/passers.rs`):
// how much of a light gets past them, worked out by formula from circles, not
// looked up in the scene, so it changes smoothly as they walk.

const MOST_PASSERS: i32 = 32;

struct Passers {
    // `x` how many; `y` the probes' spacing and `z` half a light's width, in
    // world units.
    count: vec4<f32>,
    // Each creature's place (`xy`), radius and strength (0 to 1).
    circles: array<vec4<f32>, 32>,
    // For each of `Direct`'s lights: a bit (`x`) for every creature near
    // enough to throw a shadow from it, and its reach (`y`), in world units.
    lights: array<vec4<u32>, 16>,
}

// The share of a light reaching `at`, `far` away by `way`, past one creature.
// Every part of it is continuous, however the three move.
fn past_one(circle: vec4<f32>, spacing: f32, light_half: f32, at: vec2<f32>, way: vec2<f32>, far: f32, reach: f32) -> f32 {
    let radius = circle.z;
    let to = circle.xy - at;
    // How far along the line the creature is, and how far off it. Most are
    // nowhere near it, so that is asked first.
    let before = dot(to, way);
    let after = far - before;
    let off = abs(to.x * way.y - to.y * way.x);
    if off >= radius + max(light_half, spacing) || before <= 0.0 || after <= 0.0 {
        return 1.0;
    }
    // Half the light's width as seen past the creature from here: the light's
    // own, and at least as wide as the probes' spacing on the ground here.
    let share = before / far;
    let half = max(light_half * share + spacing * (1.0 - share), 1e-3);
    // How much of that width the creature covers.
    let covered = (min(radius, off + half) - max(-radius, off - half)) / (2.0 * half);
    // None inside it: whoever carries a light never blocks it, and the ground
    // under a creature, where its own model reads its light, isn't darkened.
    let out_of_it = smoothstep(radius, radius + spacing, length(to));
    let from_light = length(to - way * far);
    let light_out = smoothstep(radius, radius + spacing, from_light);
    // Past a light's reach shadows fade away (`passers.rs`'s `FADES_BY`).
    let near = 1.0 - smoothstep(reach, reach * 1.5, from_light);
    let between = smoothstep(0.0, radius, before) * smoothstep(0.0, radius, after);
    return 1.0 - clamp(covered, 0.0, 1.0) * out_of_it * light_out * near * between * circle.w;
}

// The share of light `index`, at `light`, reaching `at` past everyone.
fn past_passers(passers: Passers, index: i32, at: vec2<f32>, light: vec2<f32>) -> f32 {
    let near = passers.lights[index].x;
    let reach = f32(passers.lights[index].y);
    let far = max(length(light - at), 1e-3);
    let way = (light - at) / far;
    var through = 1.0;
    for (var i = 0; i < MOST_PASSERS; i++) {
        let left = near >> u32(i);
        if left == 0u {
            break;
        }
        if (left & 1u) == 0u {
            continue;
        }
        through *= past_one(passers.circles[i], passers.count.y, passers.count.z, at, way, far, reach);
    }
    return through;
}
