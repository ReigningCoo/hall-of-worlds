// A World Gate's stone (hall_view/stone.rs): marble veined with mithril, burnt
// out or whole (`veins.wesl`).

import bevy_pbr::render::{
    mesh_view_bindings::globals,
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import super::burn::burnt;
import super::ease::eased;
import super::veins::{Veined, stone_share, vein_field};
@if(VERTEX_UVS_A) import super::veins::with_veins;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> veined: Veined;

// What a gold bead beside the rune band is once the stone it is set in is
// burnt: scorched, with hardly any gold left in it (times the light on it).
const SCORCHED: vec3<f32> = vec3<f32>(0.13, 0.085, 0.045);

// The gold beads, coloured `base`, burnt with the stone round them: `lit` is
// their colour as lit, `pixel` how wide a pixel is in the stone's coordinates.
fn scorched(base: vec3<f32>, lit: vec3<f32>, p: vec2<f32>, pixel: f32) -> vec3<f32> {
    let burn = eased(veined.burn, globals.time);
    let gold = 1.0 - stone_share(base);
    if burn <= 0.0 || gold <= 0.0 {
        return lit;
    }
    let light = dot(lit, vec3<f32>(0.2126, 0.7152, 0.0722));
    let share = burnt(lit, p, abs(vein_field(p) - 0.5), pixel * 4.0, burn, light, 0.0).share;
    return mix(lit, SCORCHED * light, share * gold);
}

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
        let base = pbr_input.material.base_color.rgb;
        let pixel = max(length(dpdx(in.uv)), length(dpdy(in.uv)));
        let veins = with_veins(veined, in, base, out.color.rgb);
        out.color = vec4<f32>(scorched(base, veins, in.uv, pixel), out.color.a);
    }

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
