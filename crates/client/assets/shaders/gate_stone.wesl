// A World Gate's stone (hall_view/stone.rs): marble veined with mithril, burnt
// out or whole (`veins.wesl`).

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import super::veins::Veined;
@if(VERTEX_UVS_A) import super::veins::with_veins;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> veined: Veined;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    var out: FragmentOutput;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        // The Hall's gates: light baked into the colours.
        out.color = pbr_input.material.base_color;
    }

    @if(VERTEX_UVS_A) {
        out.color = vec4<f32>(
            with_veins(veined, in, pbr_input.material.base_color.rgb, out.color.rgb),
            out.color.a,
        );
    }

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
