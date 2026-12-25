// Fog on a site (fog plan PR 5): a few thin slices over the cells with fog,
// each as see-through as a share of how much fog lies between the player and
// it (as sight thins, `shared::fog`), with drifting noise, cut by the sight
// mask and lit by radiance cascades' light where it is. Steam grey, the Fog
// spell a cooler white, the weather's mist between. Purely visual.
// See docs/context/client/dungeon_map.md (`fog`).

import bevy_pbr::render::mesh_view_bindings::{globals, view};
import super::radiance::packing::read;

struct Fog {
    // The field picture's corner (world x, z) and one over its size.
    field_place: vec4<f32>,
    // The sight mask's corner and one over its size.
    mask_place: vec4<f32>,
    // The player's place (world x, z); `z` 1 when the fog drifts, `w` 1 when
    // lit by radiance.
    viewer: vec4<f32>,
    // `x` how many slices there are, `yz` where the drawing origin is on the
    // level (wrapped, `WISP_SPAN` in fog/draw.rs), for the wisps. 64 bytes in
    // all: WebGL 2 needs a multiple of 16.
    slices: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> fog: Fog;
// A texel a cell: red how thick (1 as steam), green how much is steam, blue
// how much is a spell's, alpha 1 where the cell is open (not a wall).
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var field: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var field_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var mask_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var mask_sampler: sampler;
// Radiance's place (`model_light.wesl`'s three texels) and light.
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var place: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var radiance_light: texture_2d<f32>;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) slice: vec2<f32>,
}

struct Output {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) slice: f32,
}

// A cell in world units (`CELL_SIZE`).
const CELL: f32 = 24.0;
// Steps along the line from the player, and the furthest it is followed, in
// cells: past it the fog is as thick as sight allows anyway.
const STEPS: i32 = 12;
const FURTHEST: f32 = 24.0;
// Standing in fog, it still shows this much of its thickness.
const NEAR: f32 = 0.35;
// The most any slice hides together.
const MOST: f32 = 0.92;
// The weather's mist, the Fog spell's cooler white, steam's grey.
const MIST: vec3<f32> = vec3<f32>(0.6, 0.62, 0.65);
const SPELL: vec3<f32> = vec3<f32>(0.64, 0.68, 0.75);
const STEAM: vec3<f32> = vec3<f32>(0.72, 0.73, 0.74);
// Without radiance (never in practice: no fog in the Hall).
const UNLIT: f32 = 0.6;
const AMBIENT_LIGHT: f32 = 0.1;
// How big the noise's wisps are, in cells, and how fast they drift, in
// cells a second.
const WISP: f32 = 2.5;
const DRIFT: vec2<f32> = vec2<f32>(0.12, 0.05);
// Noise cells before the wisps repeat, so they join where the span wraps.
const PERIOD: f32 = 160.0;

@vertex
fn vertex(in: Vertex) -> Output {
    var out: Output;
    out.clip = view.clip_from_world * vec4<f32>(in.position, 1.0);
    out.world = in.position;
    out.slice = in.slice.x;
    return out;
}

// Whether the cell under `at` is open: walls are drawn thin, so fog read
// across from the next cell would show in them.
fn open_at(at: vec2<f32>) -> bool {
    let size = vec2<i32>(textureDimensions(field));
    let cell = vec2<i32>(floor((at - fog.field_place.xy) * fog.field_place.zw * vec2<f32>(size)));
    let inside = clamp(cell, vec2<i32>(0), size - vec2<i32>(1));
    return textureLoad(field, inside, 0).a > 0.5;
}

// How much of the sight mask is seen round `at`, softened over a quarter of
// a cell so the slices' ends at the edge of sight don't step.
fn seen_at(at: vec2<f32>) -> f32 {
    var sum = 0.0;
    for (var tap = 0; tap < 4; tap++) {
        let angle = f32(tap) * 1.5707963 + 0.785398;
        let near = at + vec2<f32>(cos(angle), sin(angle)) * CELL * 0.25;
        let uv = (near - fog.mask_place.xy) * fog.mask_place.zw;
        sum += textureSampleLevel(mask_picture, mask_sampler, uv, 0.0).r;
    }
    return sum / 4.0;
}

fn field_at(at: vec2<f32>) -> vec4<f32> {
    let uv = (at - fog.field_place.xy) * fog.field_place.zw;
    return textureSampleLevel(field, field_sampler, uv, 0.0);
}

// How much fog a line from the player to `at` crosses, in steam's thickness
// a cell (1 hides all), counting where it ends.
fn fog_crossed(at: vec2<f32>) -> f32 {
    let start = fog.viewer.xy;
    let span = at - start;
    let cells = min(length(span) / CELL, FURTHEST);
    var sum = 0.0;
    for (var step = 0; step < STEPS; step++) {
        let t = (f32(step) + 0.5) / f32(STEPS);
        sum += field_at(start + span * t).r;
    }
    return sum / f32(STEPS) * cells;
}

fn hash(p: vec2<f32>) -> f32 {
    let wrapped = p - floor(p / PERIOD) * PERIOD;
    let q = fract(wrapped * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let low = floor(p);
    let t = p - low;
    let s = t * t * (3.0 - 2.0 * t);
    let a = hash(low);
    let b = hash(low + vec2<f32>(1.0, 0.0));
    let c = hash(low + vec2<f32>(0.0, 1.0));
    let d = hash(low + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// Wisps between 0 and 1 at `at` on slice `slice`, drifting with the clock and
// staying where they are on the level when the drawing origin moves.
fn wisps(at: vec2<f32>, slice: f32) -> f32 {
    let drift = DRIFT * (1.0 + slice * 0.6) * globals.time * fog.viewer.z;
    let p = (at + fog.slices.yz) / (CELL * WISP) + drift + vec2<f32>(slice * 7.3, slice * 3.1);
    return 0.65 * value_noise(p) + 0.35 * value_noise(p * 2.3 - drift * 1.7);
}

// One of the four texels round a place, clamped, and its weight.
fn corner_texel(low: vec2<f32>, corner: i32, size: vec2<i32>) -> vec2<i32> {
    let offset = vec2<i32>(corner % 2, corner / 2);
    return clamp(vec2<i32>(low) + offset, vec2<i32>(0), size - vec2<i32>(1));
}

fn corner_weight(t: vec2<f32>, corner: i32) -> f32 {
    let offset = vec2<f32>(f32(corner % 2), f32(corner / 2));
    return mix(1.0 - t.x, t.x, offset.x) * mix(1.0 - t.y, t.y, offset.y);
}

// Radiance's light at `at` from every way, with the ambient and capped by
// the sky's, as models take it (`model_light.wesl`).
fn light_at(at: vec2<f32>) -> vec3<f32> {
    if fog.viewer.w < 0.5 {
        return vec3<f32>(UNLIT);
    }
    let first = textureLoad(place, vec2<i32>(0, 0), 0);
    let second = textureLoad(place, vec2<i32>(1, 0), 0);
    let third = textureLoad(place, vec2<i32>(2, 0), 0);
    let packed = second.w > 0.5;
    let size = vec2<i32>(textureDimensions(radiance_light));
    let spot = (at - first.xy) * first.zw * vec2<f32>(size) - 0.5;
    let low = floor(spot);
    var light = vec3<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let texel = corner_texel(low, corner, size);
        let found = read(textureLoad(radiance_light, texel, 0).rgb, packed);
        light += found * corner_weight(spot - low, corner);
    }
    light = max(light, vec3<f32>(third.y));
    let lit = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * light;
    let sky = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * second.rgb;
    return min(lit, max(vec3<f32>(1.0), sky));
}

@fragment
fn fragment(in: Output) -> @location(0) vec4<f32> {
    let at = in.world.xz;
    let here = field_at(at);
    let seen = seen_at(at);
    if here.r <= 0.002 || seen <= 0.01 || !open_at(at) {
        discard;
    }
    let thick = max(fog_crossed(at), here.r * NEAR);
    // The wisps thin it and thicken it, still show once it hides all, and
    // fray its edge.
    let wisp = wisps(at, in.slice);
    let amount = mix(0.55, 1.3, wisp);
    let hidden = clamp(thick * amount, 0.0, MOST) * mix(0.7, 1.0, wisp)
        * smoothstep(0.05, 0.6, here.r * mix(0.6, 1.4, wisp)) * seen;
    // Each slice's share, so all of them together hide `hidden`.
    let alpha = 1.0 - pow(1.0 - hidden, 1.0 / max(fog.slices.x, 1.0));
    let tint = mix(mix(MIST, SPELL, here.b), STEAM, here.g);
    return vec4<f32>(tint * light_at(at), alpha);
}
