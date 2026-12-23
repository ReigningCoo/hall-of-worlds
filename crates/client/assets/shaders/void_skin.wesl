// A void creature's skin (view3d/token/void_skin.rs): jet black, lit by nothing,
// with faint stars and a dim edge. Each star has a place in the model at rest (its
// own space, in millimetres), so it stays on the same bit of skin however the
// creature walks, bends or turns and wherever the camera is: nothing swims. Its
// size is in pixels, so it is a soft dot at any zoom, and it fades where the skin
// turns away, before it is too thin to draw steadily. A body fading out
// (view3d/token/fade.rs) is thinned pixel by pixel, so it stays solid black skin
// with nothing seen through it but the ground.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::skinning;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::view;

// A whole vec4, as WebGL 2 wants.
struct Void {
    // x: the brightest stars' brightness, y: the edge's.
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> skin: Void;

// The edge's colour, and what a face turned up gives, both faint.
const EDGE: vec3<f32> = vec3<f32>(0.034, 0.042, 0.125);
const ABOVE: vec3<f32> = vec3<f32>(0.002, 0.0025, 0.007);

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @if(SKINNED)
    @location(2) joint_indices: vec4<u32>,
    @if(SKINNED)
    @location(3) joint_weights: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    // At rest, in the model's own space.
    @location(0) rest: vec3<f32>,
    @location(1) rest_normal: vec3<f32>,
    @location(2) world: vec3<f32>,
    @location(3) normal: vec3<f32>,
    // How many millimetres of the model a pixel covers there.
    @location(4) pixel: f32,
    // How much of it is gone, 0 to 1: a body fading out.
    @location(5) @interpolate(flat) gone: f32,
}

@vertex
fn vertex(in: Vertex) -> Out {
@if(SKINNED)
    let world_from_local = skinning::skin_model(in.joint_indices, in.joint_weights, in.instance_index);
@else
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let local = vec4<f32>(in.position, 1.0);
    var out: Out;
    out.world = mesh_functions::mesh_position_local_to_world(world_from_local, local).xyz;
@if(SKINNED)
    out.normal = skinning::skin_normals(world_from_local, in.normal);
@else
    out.normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    out.clip = position_world_to_clip(out.world);
    out.rest = in.position;
    out.rest_normal = in.normal;
    out.gone = f32(mesh_functions::get_tag(in.instance_index)) / 255.0;
    let world_a_pixel = 2.0 * out.clip.w / (view.clip_from_view[1][1] * view.viewport.w);
    out.pixel = world_a_pixel / max(length(world_from_local[0].xyz), 1e-6);
    return out;
}

// A well-mixed whole number from one (PCG).
fn mix_bits(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A number from 0 to 1 for a cube and which number of it.
fn chance(seed: u32, n: u32) -> f32 {
    return f32(mix_bits(seed ^ mix_bits(n)) & 0xffffffu) / 16777216.0;
}

fn seed_of(cube: vec3<f32>, salt: u32) -> u32 {
    let c = bitcast<vec3<u32>>(vec3<i32>(cube));
    return mix_bits(c.x ^ mix_bits(c.y ^ mix_bits(c.z ^ mix_bits(salt))));
}

// One layer of stars: the model's space cut into cubes `side` millimetres across,
// `share` of them holding one, at most `bright`, `size` its radius in pixels. A
// star shows on the skin passing near it, laid flat on it.
fn layer(at: vec3<f32>, normal: vec3<f32>, pixel: f32, side: f32, share: f32, bright: f32, size: f32, salt: u32) -> vec3<f32> {
    // Never so wide that it would reach past the cubes looked in.
    let radius = min(size * pixel, side * 0.35);
    let low = floor(at / side - 0.5);
    var light = vec3<f32>(0.0);
    for (var n = 0; n < 8; n++) {
        let cube = low + vec3<f32>(f32(n & 1), f32((n >> 1u) & 1), f32((n >> 2u) & 1));
        let seed = seed_of(cube, salt);
        if chance(seed, 0u) > share {
            continue;
        }
        let star = (cube + vec3<f32>(chance(seed, 1u), chance(seed, 2u), chance(seed, 3u))) * side;
        let off = at - star;
        let above = dot(off, normal);
        let near = 1.0 - smoothstep(0.2, 0.35, abs(above) / side);
        let flat_off = length(off - normal * above) / radius;
        let cover = near * (1.0 - smoothstep(0.15, 1.0, flat_off));
        if cover <= 0.0 {
            continue;
        }
        // Most white, some a little blue or yellow, as the Hall's (`starfield.wesl`).
        let hue = chance(seed, 4u);
        var tint = vec3<f32>(1.0);
        if hue < 0.3 {
            tint = vec3<f32>(0.7, 0.82, 1.0);
        } else if hue > 0.85 {
            tint = vec3<f32>(1.0, 0.9, 0.7);
        }
        light += tint * cover * bright * (0.35 + 0.65 * chance(seed, 5u));
    }
    return light;
}

// An even scatter of thresholds over the pixels, 0 to 1 (interleaved gradient noise).
fn scatter(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(floor(pixel), vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fragment(in: Out, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    if in.gone > 0.0 && scatter(in.clip.xy) < in.gone {
        discard;
    }
    let normal = normalize(in.normal) * select(-1.0, 1.0, is_front);
    let rest_normal = normalize(in.rest_normal);
    let facing = clamp(dot(normal, normalize(view.world_position - in.world)), 0.0, 1.0);
    let edge = pow(1.0 - facing, 3.0);
    var light = (EDGE * edge + ABOVE * max(normal.y, 0.0)) * skin.look.y;
    let brightest = skin.look.x * smoothstep(0.15, 0.5, facing);
    // Far off the stars crowd together, so the many small ones fade away and leave
    // the few bright ones, dimmer.
    let far = smoothstep(9.0, 28.0, in.pixel);
    light += layer(in.rest, rest_normal, in.pixel, 110.0, 0.5, brightest * 0.4 * (1.0 - far), 1.3, 1u);
    light += layer(in.rest, rest_normal, in.pixel, 210.0, 0.5, brightest * (1.0 - 0.35 * far), 1.6, 2u);
    return vec4<f32>(light, 1.0);
}
