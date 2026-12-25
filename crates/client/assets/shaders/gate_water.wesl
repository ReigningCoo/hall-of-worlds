// A World Gate's water: the standard material with its picture sliding down,
// by Bevy's clock (`globals.time`), so the material needn't change every frame.
// A broken gate's is only partly there: trickles down the Hall's side, and on
// a planet's side patches of it swelling and dying away, sputtering.
// See `hall_view/water.rs`.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
};
import super::ease::eased;
import super::value_noise::noise;

struct Sliding {
    // x: pictures a second (0: still); y: 1 where it sputters, 0 where it
    // trickles; z: how often a patch comes and goes, in times a second (0:
    // still); the rest unused.
    params: vec4<f32>,
    // How much of the water is there, 0 to 1 (`ease.wesl`).
    fill: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sliding: Sliding;

const TURN: f32 = 6.2831853;
// How solid the patches of a dark gate's sputtering are at their most.
const SPUTTER: f32 = 0.6;

// How much of the water shows at a place of the sheet (in pictures, before
// sliding) when `fill` of it is there.
fn showing(at: vec2<f32>, fill: f32) -> f32 {
    // Trickles: each narrow column comes in at its own share, and wanders.
    let across = at.x * 7.0 + 0.5 * noise(vec2<f32>(at.x * 3.0, at.y * 1.5));
    let column = noise(vec2<f32>(across, 5.5));
    let trickle = smoothstep(0.0, 0.12, fill * 1.1 - column);
    // Sputtering: ragged patches, each to its own time, none ever quick.
    let ragged = noise(at * 2.3 + vec2<f32>(3.0, 8.0)) * 0.65 + noise(at * 7.0) * 0.35;
    let beat = noise(at * 0.9 + vec2<f32>(17.0, 4.0)) * 3.0;
    let swell = 0.5 + 0.5 * sin(TURN * (fract(globals.time * sliding.params.z) + beat));
    let least = mix(0.62 - 0.22 * swell, -0.2, fill);
    let patches = smoothstep(least, least + 0.16, ragged) * mix(SPUTTER, 1.0, fill);
    return mix(trickle, patches, sliding.params.y);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var input = in;
    input.uv = in.uv - vec2<f32>(0.0, fract(globals.time * sliding.params.x));
    var pbr_input = pbr_input_from_standard_material(input, is_front);
    let fill = eased(sliding.fill, globals.time);
    if fill < 1.0 {
        pbr_input.material.base_color.a *= showing(in.uv, fill);
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    var out: FragmentOutput;
    // Unlit, as the standard material it extends.
    out.color = pbr_input.material.base_color;
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
