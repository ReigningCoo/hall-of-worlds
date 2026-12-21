// The starfield behind the Hall and The Way Inn (starfield): a sphere kept on
// the camera, drawn at the far plane so everything covers it. Its stars are
// picked by direction only, so they are at infinity: turning the camera
// turns them, moving it never does. Each cube face is cut into grids in
// three layers (many dim, fewer brighter, a few bright); each square holds
// nothing or one star at a hashed spot, brightness and tint, a dot of a few
// pixels at any zoom (`fwidth`). Nothing moves.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::view;

// A whole vec4, as WebGL 2 wants.
struct Stars {
    // x: density (1 as written here), y: the brightest stars' brightness.
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stars: Stars;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(in.position, 1.0),
    ).xyz;
    var out: Out;
    out.clip = position_world_to_clip(world);
    // At the far plane (Bevy's depth runs from 1 near to 0 at infinity), so
    // anything drawn is in front.
    out.clip.z = 0.0;
    out.world = world;
    return out;
}

// A well-mixed whole number from one (PCG).
fn mix_bits(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A number from 0 to 1 for a square and which number of it.
fn chance(seed: u32, n: u32) -> f32 {
    return f32(mix_bits(seed ^ mix_bits(n)) & 0xffffffu) / 16777216.0;
}

// Which cube face a direction is on (0 to 5), and where on it (-1 to 1).
fn face_of(dir: vec3<f32>) -> vec3<f32> {
    let a = abs(dir);
    if a.x >= a.y && a.x >= a.z {
        return vec3<f32>(select(1.0, 0.0, dir.x > 0.0), dir.y / a.x, dir.z / a.x);
    }
    if a.y >= a.z {
        return vec3<f32>(select(3.0, 2.0, dir.y > 0.0), dir.x / a.y, dir.z / a.y);
    }
    return vec3<f32>(select(5.0, 4.0, dir.z > 0.0), dir.x / a.z, dir.y / a.z);
}

// The direction a spot on a face stands for.
fn direction_of(face: f32, at: vec2<f32>) -> vec3<f32> {
    let f = u32(face);
    let s = select(-1.0, 1.0, f % 2u == 0u);
    if f < 2u {
        return normalize(vec3<f32>(s, at.x, at.y));
    }
    if f < 4u {
        return normalize(vec3<f32>(at.x, s, at.y));
    }
    return normalize(vec3<f32>(at.x, at.y, s));
}

// One layer of stars: `squares` across a face, `share` of them holding one,
// `bright` at most, `size` their radius in pixels.
fn layer(dir: vec3<f32>, pixel: f32, squares: f32, share: f32, bright: f32, size: f32, salt: u32) -> vec3<f32> {
    let on_face = face_of(dir);
    let grid = (on_face.yz * 0.5 + 0.5) * squares;
    let square = clamp(floor(grid), vec2<f32>(0.0), vec2<f32>(squares - 1.0));
    let seed = mix_bits(salt ^ mix_bits(u32(on_face.x) * 7919u + u32(square.x) * 131u + u32(square.y)));
    if chance(seed, 0u) > share * stars.params.x {
        return vec3<f32>(0.0);
    }
    // Kept away from the square's edges, so no star is cut in half.
    let spot = square + vec2<f32>(0.2 + 0.6 * chance(seed, 1u), 0.2 + 0.6 * chance(seed, 2u));
    let star = direction_of(on_face.x, spot / squares * 2.0 - 1.0);
    let off = length(dir - star) / pixel;
    let cover = 1.0 - smoothstep(size * 0.5, size, off);
    if cover <= 0.0 {
        return vec3<f32>(0.0);
    }
    // Most white, some a little blue or yellow.
    let hue = chance(seed, 3u);
    var tint = vec3<f32>(1.0);
    if hue < 0.2 {
        tint = vec3<f32>(0.75, 0.85, 1.0);
    } else if hue > 0.8 {
        tint = vec3<f32>(1.0, 0.9, 0.7);
    }
    let strength = bright * (0.3 + 0.7 * chance(seed, 4u) * chance(seed, 4u));
    return tint * strength * cover;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let dir = normalize(in.world - view.world_position);
    // How far the direction turns from one pixel to the next.
    let pixel = max(length(fwidth(dir)), 1e-6);
    let brightest = stars.params.y;
    var light = layer(dir, pixel, 160.0, 0.12, brightest * 0.45, 1.2, 1u);
    light += layer(dir, pixel, 60.0, 0.12, brightest * 0.75, 1.5, 2u);
    light += layer(dir, pixel, 22.0, 0.12, brightest, 1.9, 3u);
    return vec4<f32>(light, 1.0);
}
