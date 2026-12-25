// The wind for grass's and trees' vertex stages (grass and wind plan PR 3):
// gusts as scrolling noise pinned to the level (crossing a field as they
// go), driven by Bevy's clock so the material isn't written every frame;
// grass bends and parts round creatures, trees lean. Order of `Sway` matches
// `SwayParams` in sight_lines/material/sway.rs. Nothing here affects the
// game. See docs/context/client/dungeon_map.md (wind).

import bevy_pbr::render::mesh_view_bindings::globals;
import super::mask_params::mask;

struct Sway {
    // The way it blows (world x, z), how hard for grass, how far trees lean.
    wind: vec4<f32>,
    // `x` 1 for trees' vertex stage, `y` how many of `parting` are used.
    shape: vec4<f32>,
    // Creatures standing in grass: world x, z and their base's radius.
    parting: array<vec4<f32>, 16>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(110) var<uniform> sway: Sway;

// World units across one gust, and gusts crossed a second.
const GUST_SIZE: f32 = 150.0;
const GUST_SPEED: f32 = 0.35;
// Noise cells before the pattern repeats (hashes stay small and exact).
const PERIOD: f32 = 256.0;
// Trees lean at most this far (radians, about 4 degrees), and the trunk
// bends over this many world units up from the foot.
const TREE_LEAN: f32 = 0.07;
const TREE_BEND: f32 = 24.0;

// How far across the level the swaying's waves go before they come round:
// ten of the noise's repeats, so both of `gust`'s layers fit it whole.
const SPAN: f32 = GUST_SIZE * PERIOD * 10.0;
// Waves across the span, east and south: blades fluttering, trees rocking.
// Whole numbers, so nothing jumps where the span starts again.
const FLUTTER_WAVES: vec2<f32> = vec2<f32>(22613.0, 14057.0);
const ROCK_WAVES: vec2<f32> = vec2<f32>(6723.0, 4278.0);

// A hash of a whole noise cell, 0 to 1.
fn hash(cell: vec2<f32>) -> f32 {
    let wrapped = cell - floor(cell / PERIOD) * PERIOD;
    var h = (u32(wrapped.x) * 73856093u) ^ (u32(wrapped.y) * 19349663u);
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return f32(h & 65535u) / 65535.0;
}

// Smooth value noise, 0 to 1.
fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let f = at - cell;
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash(cell);
    let b = hash(cell + vec2<f32>(1.0, 0.0));
    let c = hash(cell + vec2<f32>(0.0, 1.0));
    let d = hash(cell + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// A place pinned to the level (the drawing origin added back, wrapped so
// large levels stay exact), so nothing jumps when the origin moves.
fn pinned(world: vec2<f32>) -> vec2<f32> {
    let shift = mask.world_shift - floor(mask.world_shift / SPAN) * SPAN;
    return world + shift;
}

// Where a place is in its sway, in radians, with `waves` across the span.
fn sway_phase(world: vec2<f32>, waves: vec2<f32>) -> f32 {
    return 6.2831853 * fract(dot(pinned(world) / SPAN, waves));
}

// How strong the gust is at a place now, 0 to 1, `speed` times grass's.
fn gust(world: vec2<f32>, speed: f32) -> f32 {
    let at = pinned(world) / GUST_SIZE - sway.wind.xy * globals.time * GUST_SPEED * speed;
    return 0.65 * noise(at) + 0.35 * noise(at * 2.7 + vec2<f32>(17.0, 31.0));
}

// How far a blade `height` tall rooted at `root` (world x, z) has its tip
// pushed sideways (world units): bent by the wind, leaning away from
// creatures standing in it, never past lying down.
fn blade_push(root: vec2<f32>, height: f32) -> vec2<f32> {
    let strength = sway.wind.z;
    let towards = sway.wind.xy;
    let g = gust(root, 1.0);
    let phase = sway_phase(root, FLUTTER_WAVES);
    let flutter = sin(globals.time * 4.0 + phase) * (0.05 + 0.1 * strength);
    let across = vec2<f32>(-towards.y, towards.x);
    var push = (towards * strength * (0.1 + 0.6 * g) + across * flutter * strength) * height;
    for (var i = 0u; i < u32(sway.shape.y); i++) {
        let creature = sway.parting[i];
        let away = root - creature.xy;
        let distance = length(away);
        let reach = creature.z * 1.4 + 1.5;
        if distance < reach {
            let side = select(vec2<f32>(1.0, 0.0), away / distance, distance > 0.01);
            push += side * (1.0 - distance / reach) * height * 1.2;
        }
    }
    let most = height * 0.9;
    let length_now = length(push);
    if length_now > most {
        push *= most / length_now;
    }
    return push;
}

// How far a tree standing at `foot` (world x, z) moves a point `height`
// world units above it, sideways (x, z) and down (y).
fn tree_lean(foot: vec2<f32>, height: f32) -> vec3<f32> {
    let lean = sway.wind.w;
    if lean <= 0.0 || height <= 0.0 {
        return vec3<f32>(0.0);
    }
    let g = gust(foot, 0.5);
    let phase = sway_phase(foot, ROCK_WAVES);
    let rock = 0.55 + 0.45 * sin(globals.time * 0.9 + phase);
    let angle = TREE_LEAN * lean * (0.5 + 0.5 * g) * rock;
    let bend = min(height / TREE_BEND, 1.0);
    let sideways = height * angle * bend;
    return vec3<f32>(sway.wind.x * sideways, -0.5 * height * angle * angle, sway.wind.y * sideways);
}
