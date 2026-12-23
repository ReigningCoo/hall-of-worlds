// The target ring (`target`): black with a white edge and four ticks pointing
// in, drawn on the ground's own triangles by how far each place is from the
// target's feet, so it lies on every bump. It turns by Bevy's clock here.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::globals;

// Whole vec4s, as WebGL 2 wants.
struct Ring {
    // In world units: out to the black line's outer side, the line's width,
    // in to where the ticks end, and the white edge's width.
    ring: vec4<f32>,
    // x: 1 with Reduce Motion (still).
    motion: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: Ring;

// One turn every this many seconds: a whole number of them in the hour Bevy's
// clock wraps at.
const TURN_SECONDS: f32 = 8.0;
const TAU: f32 = 6.2831853;
const HALF_ROOT_2: f32 = 0.70710678;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // From the feet, along the ground, in world units.
    @location(1) from_feet: vec2<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) from_feet: vec2<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(in.position, 1.0),
    );
    var out: Out;
    out.clip = position_world_to_clip(world.xyz);
    out.from_feet = in.from_feet;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    // How much ground a pixel covers, for smooth edges at any distance.
    let pixel = max(length(fwidth(in.from_feet)) * HALF_ROOT_2, 0.0001);

    let turning = select(globals.time / TURN_SECONDS * TAU, 0.0, look.motion.x > 0.5);
    let sine = sin(turning);
    let cosine = cos(turning);
    let p = vec2<f32>(
        cosine * in.from_feet.x + sine * in.from_feet.y,
        cosine * in.from_feet.y - sine * in.from_feet.x,
    );
    let half_line = look.ring.y * 0.5;
    let round = abs(length(p) - (look.ring.x - half_line)) - half_line;
    // The ticks lie on the diagonals: folded onto one of them.
    let folded = abs(p);
    let along = (folded.x + folded.y) * HALF_ROOT_2;
    let across = abs(folded.x - folded.y) * HALF_ROOT_2;
    let ends = vec2<f32>(look.ring.z, look.ring.x - half_line);
    let tick = max(
        across - half_line,
        abs(along - (ends.x + ends.y) * 0.5) - (ends.y - ends.x) * 0.5,
    );
    // How far outside the black it is.
    let past = min(round, tick);

    let cover = 1.0 - smoothstep(-0.5 * pixel, 0.5 * pixel, past - look.ring.w);
    if cover <= 0.02 {
        discard;
    }
    let white = smoothstep(-0.5 * pixel, 0.5 * pixel, past);
    return vec4<f32>(white, white, white, cover);
}
