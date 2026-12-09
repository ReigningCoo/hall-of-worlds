// The glints where The Way Inn is gone into and left (inn_glints): a cell's
// quad lying on the floor, split into a grid; each square of it holds
// nothing or one sliver of mica, almost invisible, that flashes now and then
// by Bevy's clock and whenever its tilted face turns the light towards the
// view. Everything moving happens here, so the material never changes while
// it plays. A faint golden tile lies under them.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::{globals, view};

// A whole vec4, as WebGL 2 wants.
struct Mica {
    // x: 1 with Reduce Motion (no flashes in time); y: the golden tile's alpha.
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mica: Mica;

// Squares across the quad, each holding at most one fleck (12 before the
// flecks were made twice as large).
const GRID: f32 = 8.0;
// How many squares hold one.
const FLECKS: f32 = 0.5;
// How much a fleck shows when not glinting: almost nothing.
const RESTING: f32 = 0.06;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
    // The quad's middle and its axes in the world (it may lie tilted, on the
    // bent Hall).
    @location(2) @interpolate(flat) middle: vec3<f32>,
    @location(3) @interpolate(flat) across: vec3<f32>,
    @location(4) @interpolate(flat) along: vec3<f32>,
    @location(5) @interpolate(flat) up: vec3<f32>,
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
    out.world = world;
    out.uv = in.uv;
    out.middle = world_from_local[3].xyz;
    out.across = normalize(world_from_local[0].xyz);
    out.along = normalize(world_from_local[1].xyz);
    out.up = normalize(world_from_local[2].xyz);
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

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    // Each quad's flecks differ by where it lies.
    let place = vec2<i32>(floor(in.middle.xz * 4.0));
    let tile = mix_bits(bitcast<u32>(place.x) ^ mix_bits(bitcast<u32>(place.y)));
    let grid = in.uv * GRID;
    let square = vec2<u32>(clamp(floor(grid), vec2<f32>(0.0), vec2<f32>(GRID - 1.0)));
    let seed = mix_bits(tile ^ mix_bits(square.x * 131u + square.y));
    let inside_square = fract(grid);

    // The golden tile, fading out at the quad's edges.
    let edge = min(min(in.uv.x, 1.0 - in.uv.x), min(in.uv.y, 1.0 - in.uv.y));
    let glass_alpha = mica.params.y * smoothstep(0.0, 0.12, edge);
    let glass = vec4<f32>(0.85, 0.66, 0.28, glass_alpha);

    if chance(seed, 0u) > FLECKS {
        return glass;
    }

    // The fleck: a thin, turned, lopsided diamond somewhere in its square.
    let centre = vec2<f32>(0.33 + 0.34 * chance(seed, 1u), 0.33 + 0.34 * chance(seed, 2u));
    let turn = chance(seed, 3u) * 3.14159;
    let reach = 0.13 + 0.2 * chance(seed, 4u);
    let thin = reach * (0.25 + 0.35 * chance(seed, 5u));
    let offset = inside_square - centre;
    let u = cos(turn) * offset.x + sin(turn) * offset.y;
    let v = -sin(turn) * offset.x + cos(turn) * offset.y;
    let lean = 1.0 + 0.5 * (chance(seed, 6u) - 0.5) * sign(u);
    let shape = abs(u) / (reach * lean) + abs(v) / thin;
    let cover = 1.0 - smoothstep(0.8, 1.0, shape);
    if cover <= 0.0 {
        return glass;
    }

    // By angle: its face tilted a little its own way, catching a light from
    // high up towards the view.
    let tilt = (in.across * (chance(seed, 7u) - 0.5) + in.along * (chance(seed, 8u) - 0.5)) * 0.9;
    let normal = normalize(in.up + tilt);
    let to_view = normalize(view.world_position - in.world);
    let light = normalize(in.up * 2.0 + in.across * 0.6 + in.along * 0.3);
    let half_way = normalize(to_view + light);
    let angle = pow(max(dot(normal, half_way), 0.0), 90.0);

    // By time: a short sharp flash every few seconds, each fleck at its own
    // moment; none with Reduce Motion.
    var flash = 0.0;
    if mica.params.x == 0.0 {
        let every = 3.0 + 5.0 * chance(seed, 9u);
        let at = fract(globals.time / every + chance(seed, 10u) + f32(tile & 1023u) / 1024.0);
        let from_peak = (at - 0.5) * every / 0.09;
        flash = exp(-from_peak * from_peak);
    }

    let tint = mix(vec3<f32>(0.82, 0.88, 1.0), vec3<f32>(1.0, 0.95, 0.85), chance(seed, 11u));
    let shine = clamp(RESTING + 0.8 * flash + 0.6 * angle, 0.0, 0.95);
    let fleck = vec4<f32>(tint * (1.0 + flash + angle), shine * cover);

    // The fleck over the glass.
    let alpha = fleck.a + glass.a * (1.0 - fleck.a);
    let colour = (fleck.rgb * fleck.a + glass.rgb * glass.a * (1.0 - fleck.a)) / max(alpha, 0.0001);
    return vec4<f32>(colour, alpha);
}
