// A sound marker (sound_marks): standing where a heard sound was made, facing
// the camera (built here from the view's right and up), a
// translucent white circle, 2 or 3 arcs either side along the quad's x axis,
// and a waveform from the circle's edge out past the arcs either side. Everything moving (the
// fade and the waveform) comes from Bevy's clock here, so the material never
// changes while it shows.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::{globals, view};

// A whole vec4, as WebGL 2 wants.
struct Mark {
    // x: how loud it was heard, 0 to 1; y: Bevy's clock when it was heard
    // (wrapping every hour, as `globals.time`); z: how many arcs a side;
    // w: 1 with Reduce Motion (the waveform still).
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> mark: Mark;

// How long it shows, in seconds, fading all the while.
const LIFE: f32 = 1.0;
// The circle's radius, the first arc's and the gap between arcs, in halves
// of the quad.
const CIRCLE: f32 = 0.12;
const FIRST_ARC: f32 = 0.25;
const ARC_GAP: f32 = 0.11;
// How far round each arc goes either side of the x axis, in radians.
const ARC_SPREAD: f32 = 0.65;
// Where the waveform ends.
const WAVE_END: f32 = 0.69;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vertex(in: Vertex) -> Out {
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    // The marker's middle, then the quad laid across the screen and up it.
    let middle = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(0.0, 0.0, 0.0, 1.0),
    ).xyz;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let world = middle + right * in.position.x + up * in.position.y;
    var out: Out;
    out.clip = position_world_to_clip(world);
    out.uv = in.uv;
    return out;
}

// How much a line `distance` from its middle covers, `half` thick.
fn line(distance: f32, half: f32) -> f32 {
    return 1.0 - smoothstep(half * 0.5, half, abs(distance));
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    var age = globals.time - mark.params.y;
    if age < 0.0 {
        age = age + 3600.0;
    }
    let left = clamp(1.0 - age / LIFE, 0.0, 1.0);
    if left <= 0.0 {
        discard;
    }
    let p = (in.uv - vec2<f32>(0.5)) * 2.0;
    let r = length(p);

    // The circle, filled faintly, its edge brighter.
    var cover = 0.35 * (1.0 - smoothstep(CIRCLE - 0.01, CIRCLE + 0.01, r));
    cover = max(cover, 0.9 * line(r - CIRCLE, 0.025));

    // The arcs either side, along the x axis.
    let angle = atan2(abs(p.y), abs(p.x));
    if angle < ARC_SPREAD {
        let fade_ends = 1.0 - smoothstep(ARC_SPREAD * 0.7, ARC_SPREAD, angle);
        for (var i = 0; i < i32(mark.params.z); i = i + 1) {
            let radius = FIRST_ARC + ARC_GAP * f32(i);
            cover = max(cover, 0.8 * fade_ends * line(r - radius, 0.015));
        }
    }

    // The waveform, from the circle's edge out past the arcs, either side.
    let out = abs(p.x);
    if out > CIRCLE && out < WAVE_END {
        let along = (out - CIRCLE) / (WAVE_END - CIRCLE);
        let moving = select(globals.time, 0.0, mark.params.w > 0.5);
        let height = 0.09 * sin(3.14159 * along) * sin(along * 28.0 - moving * 9.0);
        cover = max(cover, 0.95 * line(p.y - height, 0.028));
    }

    let alpha = cover * mark.params.x * left;
    if alpha <= 0.002 {
        discard;
    }
    return vec4<f32>(1.0, 1.0, 1.0, alpha);
}
