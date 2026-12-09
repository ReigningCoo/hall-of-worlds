// Puddles and patches of snow on a site's outside ground. Each patch is a
// square on the ground holding its place across it (-1 to 1 each way) and two
// numbers: how late it appears as the ground gets wetter, and its shape. One
// wetness and one snow for the whole site grow them. Nothing here affects the
// game.

import bevy_pbr::render::mesh_view_bindings::view;

struct Ground {
    // Puddles, 0 (dry) to 1.
    wet: f32,
    // Snow lying, 0 to 1.
    snow: f32,
    spare: f32,
    spare_2: f32,
    // `rgb`: what to multiply colours by to look lit.
    light: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ground: Ground;

struct Vertex {
    @location(0) place: vec3<f32>,
    @location(1) across: vec2<f32>,
    @location(2) rolls: vec2<f32>,
}

struct Output {
    @builtin(position) clip: vec4<f32>,
    @location(0) across: vec2<f32>,
    @location(1) rolls: vec2<f32>,
}

const TAU: f32 = 6.2831853;

// Linear colours. Puddles' water: a dark grey-blue, darker still to the edge, with the sky's
// glint on it; and the damp ground round them.
const WATER: vec3<f32> = vec3<f32>(0.045, 0.06, 0.085);
const WATER_EDGE: vec3<f32> = vec3<f32>(0.02, 0.025, 0.035);
const GLINT: vec3<f32> = vec3<f32>(0.2, 0.23, 0.27);
const DAMP: vec3<f32> = vec3<f32>(0.015, 0.012, 0.008);
const SNOW: vec3<f32> = vec3<f32>(0.92, 0.94, 0.98);
const SNOW_EDGE: vec3<f32> = vec3<f32>(0.75, 0.8, 0.9);

@vertex
fn vertex(in: Vertex) -> Output {
    var out: Output;
    out.clip = view.clip_from_world * vec4<f32>(in.place, 1.0);
    out.across = in.across;
    out.rolls = in.rolls;
    return out;
}

// How far grown a patch is (0 to 1) when the ground is `level` wet or snowy:
// late ones only in the wettest.
fn grown(level: f32, late: f32) -> f32 {
    let start = 0.05 + 0.75 * late;
    return clamp((level - start) * 3.0, 0.0, 1.0);
}

// 1 well inside `edge`, 0 past it, soft between.
fn inside(reach: f32, edge: f32) -> f32 {
    return 1.0 - smoothstep(edge * 0.85, edge, reach);
}

@fragment
fn fragment(in: Output) -> @location(0) vec4<f32> {
    // A wobbly round: how far out this point is against its patch's shape.
    let angle = atan2(in.across.y, in.across.x);
    let shape = in.rolls.y * TAU;
    let wobble = 1.0 + 0.18 * sin(3.0 * angle + shape) + 0.1 * sin(5.0 * angle + 2.7 * shape);
    let reach = length(in.across) * wobble;
    let light = ground.light.rgb;

    let snow = grown(ground.snow, in.rolls.x);
    if snow > 0.0 {
        let edge = 0.3 + 0.4 * snow;
        let alpha = 0.92 * inside(reach, edge);
        if alpha <= 0.0 {
            discard;
        }
        let colour = mix(SNOW, SNOW_EDGE, smoothstep(0.0, edge, reach));
        return vec4<f32>(colour * light, alpha);
    }

    let wet = grown(ground.wet, in.rolls.x);
    if wet <= 0.0 {
        discard;
    }
    let edge = 0.25 + 0.45 * wet;
    let damp = edge * 1.3;
    if reach >= damp {
        discard;
    }
    // Deeper water is less see-through.
    let depth = 0.45 + 0.4 * ground.wet;
    let water = inside(reach, edge);
    // The glint: a soft streak off the middle, the same way on every puddle.
    let streak = (in.across - vec2<f32>(-0.15, -0.2) * edge) * vec2<f32>(1.0, 2.5);
    let glint = 1.0 - smoothstep(0.0, 0.35 * edge, length(streak));
    let colour = mix(WATER, WATER_EDGE, smoothstep(0.0, edge, reach)) + GLINT * glint;
    let ring = 0.25 * wet * (1.0 - smoothstep(edge, damp, reach));
    let alpha = depth * water + ring * (1.0 - water);
    let shade = mix(DAMP, colour, water);
    return vec4<f32>(shade * light, alpha);
}
