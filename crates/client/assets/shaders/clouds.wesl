// The world map's cloud layer: a see-through sheet over the terrain window,
// ending in the same hard edge (the mesh is cut to it), its shape from the
// low-resolution sky texture with some fine detail added. The mesh is a flat
// grid round the player, lifted here to the cloud base (the texture's alpha),
// so peaks above it rise through the sheet.

import bevy_pbr::render::mesh_view_bindings::{globals, view};

struct Sky {
    origin_a: vec2<f32>,
    origin_b: vec2<f32>,
    extent: f32,
    // How far between the moments when written, and Bevy's clock then.
    blend_from: f32,
    written: f32,
    // The sea as drawn; the cloud base (alpha) is measured from it.
    sea_level: f32,
    half: f32,
    right: vec2<f32>,
    towards: vec2<f32>,
    centre: vec2<f32>,
    light: vec4<f32>,
    shown: vec4<f32>,
    still: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var sky_a: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sky_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var sky_b: texture_2d<f32>;

// How far from the first moment of the sky to the second, now: from when the
// material was written, by Bevy's clock, so it needn't change every frame
// (`world_map/sky/update.rs`).
fn blend_now() -> f32 {
    var since = globals.time - sky.written;
    // Bevy's clock wraps (`still.w` seconds).
    if since < 0.0 {
        since += sky.still.w;
    }
    return clamp(sky.blend_from + since * sky.still.z, 0.0, 1.0);
}

// The sky here: two moments of it, faded between so it changes smoothly.
// Level 0, as vertex shaders have no level of detail of their own.
fn sky_at(place: vec2<f32>) -> vec4<f32> {
    return mix(
        textureSampleLevel(sky_a, sky_sampler, (place - sky.origin_a) / sky.extent, 0.0),
        textureSampleLevel(sky_b, sky_sampler, (place - sky.origin_b) / sky.extent, 0.0),
        blend_now(),
    );
}

// Drawn units above the sea at an alpha of 1: `BASE_SPAN` in
// `world_map/sky/base.rs` (255 steps of 20 m).
const BASE_SPAN: f32 = 51.0;

struct Vertex {
    @location(0) position: vec3<f32>,
}

struct Output {
    @builtin(position) clip: vec4<f32>,
    // Where on the map, in grid units.
    @location(0) place: vec2<f32>,
}

@vertex
fn vertex(in: Vertex) -> Output {
    var out: Output;
    out.place = sky.centre + in.position.xz;
    // Not drawn at all with the Clouds setting off.
    if sky.shown.x < 0.5 {
        out.clip = vec4<f32>(0.0, 0.0, 2.0, 1.0);
        return out;
    }
    let base = sky.sea_level + sky_at(out.place).a * BASE_SPAN;
    out.clip = view.clip_from_world * vec4<f32>(out.place.x, base, out.place.y, 1.0);
    return out;
}

// The thickest cloud still lets this much of the map show.
const MOST_OPAQUE: f32 = 0.3;

// Grid units across each block of cloud, for a chunky, low-resolution look:
// about 8 screen pixels in the starting view.
const BLOCK: f32 = 2.5;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// Smooth gradient noise, about 0..1: random slopes at whole coordinates, which
// shows the grid much less than random values there would.
fn slope_at(cell: vec2<f32>, offset: vec2<f32>) -> f32 {
    let angle = hash(cell) * 6.2831853;
    return dot(vec2<f32>(cos(angle), sin(angle)), offset);
}

fn smooth_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let value = mix(
        mix(slope_at(cell, f), slope_at(cell + vec2<f32>(1.0, 0.0), f - vec2<f32>(1.0, 0.0)), u.x),
        mix(slope_at(cell + vec2<f32>(0.0, 1.0), f - vec2<f32>(0.0, 1.0)), slope_at(cell + vec2<f32>(1.0, 1.0), f - vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
    return clamp(0.5 + value * 0.9, 0.0, 1.0);
}

// A turn of the coordinates between layers, so grid lines don't show.
const TURN: mat2x2<f32> = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);

@fragment
fn fragment(in: Output) -> @location(0) vec4<f32> {
    // The whole block takes the look of its middle.
    let place = (floor(in.place / BLOCK) + 0.5) * BLOCK;
    let cell = sky_at(place);

    let wrapped = place % 4096.0;
    let detail = smooth_noise(TURN * wrapped / 26.0) * 0.6 + smooth_noise(TURN * TURN * wrapped / 11.0) * 0.4;
    let thickness = smoothstep(0.2, 0.85, cell.r + (detail - 0.5) * 0.4);

    let colour = mix(vec3<f32>(0.9, 0.92, 0.95), vec3<f32>(0.3, 0.32, 0.36), cell.g);
    return vec4<f32>(colour * sky.light.rgb, thickness * MOST_OPAQUE * sky.shown.x);
}
