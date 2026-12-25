// The Astrolabe's stone (astrolabe/stone.rs): the gates' own, veins and all
// (`veins.wesl`), lit as creatures' models are where it stands
// (`model_light.wesl`), rather than with light baked in as the Hall's gates are.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};
import super::model_light::model_light;
import super::veins::Veined;
@if(VERTEX_UVS_A) import super::veins::with_veins;

struct LitStone {
    // `x` 1 when lit by radiance.
    on: vec4<f32>,
    veined: Veined,
}

// Radiance's own pictures are `model_light.wesl`'s, at 101 to 103.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> stone: LitStone;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    let base = pbr_input.material.base_color;
    var out: FragmentOutput;
    if stone.on.x > 0.5 {
        let normal = normalize(in.world_normal);
        let light = model_light(in.world_position, normal, in.position.xy);
        out.color = vec4<f32>(base.rgb * light, base.a);
    } else {
        out.color = apply_pbr_lighting(pbr_input);
    }
    @if(VERTEX_UVS_A) {
        out.color = vec4<f32>(with_veins(stone.veined, in, base.rgb, out.color.rgb), out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
