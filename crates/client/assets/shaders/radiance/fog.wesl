// Fog in radiance's light (fog plan PR 6, `radiance/fog.rs`): a ray crossing
// the fog field keeps only what gets through and gains the light the fog
// scatters back towards it, read from last frame's light where the fog is.
// The field is a texel a cell (`dungeon_map`'s `fog/`): red the thickness,
// 1 as thick as steam, sampled linearly so the fog has no hard cell edges.

import super::packing::read;

struct Fog {
    field_min: vec2<f32>,
    field_size: vec2<f32>,
    last_min: vec2<f32>,
    last_size: vec2<f32>,
    // Light through a world unit of the thickest fog is `e^-depth`; 0 when
    // there is no fog: every ray then skips it.
    depth: f32,
    // The share of the light in fog scattered back; 0: only dimmed.
    scatter: f32,
    // The gather's gain and least light, taken off last frame's light.
    gain: f32,
    least: f32,
    // The longest step through fog, in world units.
    step: f32,
    // 1 when light is kept in 8 bits (`packing.wesl`); 64 bytes in all.
    packed: f32,
    spare_a: f32,
    spare_b: f32,
}

// The most steps through fog a ray takes: longer ones take longer steps.
const MOST_FOG_STEPS: i32 = 32;
// Less than this gets through: as good as nothing.
const NOTHING: f32 = 0.004;

// Whether there is any fog to cross.
fn foggy(fog: Fog) -> bool {
    return fog.depth > 0.0;
}

// How thick the fog is at a place (1 as thick as steam), none outside the
// field.
fn fog_at(fog: Fog, field: texture_2d<f32>, field_sampler: sampler, place: vec2<f32>) -> f32 {
    let at = (place - fog.field_min) / fog.field_size;
    if any(at < vec2<f32>(0.0)) || any(at >= vec2<f32>(1.0)) {
        return 0.0;
    }
    return textureSampleLevel(field, field_sampler, at, 0.0).r;
}

// The light at a place last frame, as a ray's light (the gather's gain and
// least light taken off), none outside the area it was made over.
fn last_light(fog: Fog, light: texture_2d<f32>, place: vec2<f32>) -> vec3<f32> {
    if any(fog.last_size <= vec2<f32>(0.0)) {
        return vec3<f32>(0.0);
    }
    let then = (place - fog.last_min) / fog.last_size;
    if any(then < vec2<f32>(0.0)) || any(then >= vec2<f32>(1.0)) {
        return vec3<f32>(0.0);
    }
    let size = vec2<i32>(textureDimensions(light));
    let texel = clamp(vec2<i32>(then * vec2<f32>(size)), vec2<i32>(0), size - vec2<i32>(1));
    let found = read(textureLoad(light, texel, 0).rgb, fog.packed > 0.5);
    return max(found - vec3<f32>(fog.least), vec3<f32>(0.0)) / fog.gain;
}

// The steps from `a` to `b`: how many, and how long each.
fn fog_steps(fog: Fog, a: f32, b: f32) -> vec2<f32> {
    let length_of = max(b - a, 0.0);
    let count = clamp(ceil(length_of / max(fog.step, 1e-3)), 1.0, f32(MOST_FOG_STEPS));
    return vec2<f32>(count, length_of / count);
}

// The fog crossed from `start` along `way` between `a` and `b`: the light it
// scatters back towards `start` (`rgb`) and how much of what lies beyond
// gets through (alpha).
fn through_fog(
    fog: Fog,
    field: texture_2d<f32>,
    field_sampler: sampler,
    light: texture_2d<f32>,
    start: vec2<f32>,
    way: vec2<f32>,
    a: f32,
    b: f32,
) -> vec4<f32> {
    if !foggy(fog) || b <= a {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    if fog.scatter <= 0.0 {
        // Only dimmed (Low): no light to read on the way.
        return vec4<f32>(0.0, 0.0, 0.0, fog_share(fog, field, field_sampler, start + way * a, start + way * b));
    }
    let steps = fog_steps(fog, a, b);
    var through = 1.0;
    var scattered = vec3<f32>(0.0);
    for (var i = 0; i < MOST_FOG_STEPS; i++) {
        if f32(i) >= steps.x || through < NOTHING {
            break;
        }
        let place = start + way * (a + (f32(i) + 0.5) * steps.y);
        let thick = fog_at(fog, field, field_sampler, place);
        if thick <= 0.0 {
            continue;
        }
        let caught = 1.0 - exp(-fog.depth * thick * steps.y);
        scattered += through * caught * fog.scatter * last_light(fog, light, place);
        through *= 1.0 - caught;
    }
    return vec4<f32>(scattered, through);
}

// How much light gets through the fog on the line from `start` to `end`.
fn fog_share(
    fog: Fog,
    field: texture_2d<f32>,
    field_sampler: sampler,
    start: vec2<f32>,
    end: vec2<f32>,
) -> f32 {
    if !foggy(fog) {
        return 1.0;
    }
    let along = end - start;
    let steps = fog_steps(fog, 0.0, length(along));
    let way = along / max(length(along), 1e-4);
    var thick = 0.0;
    for (var i = 0; i < MOST_FOG_STEPS; i++) {
        if f32(i) >= steps.x {
            break;
        }
        thick += fog_at(fog, field, field_sampler, start + way * (f32(i) + 0.5) * steps.y);
    }
    return exp(-fog.depth * thick * steps.y);
}
