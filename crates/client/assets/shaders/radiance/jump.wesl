// One jump of the jump flood (`radiance/jump_flood.rs`): the nearest seed
// known to this pixel or to any of the eight `step` pixels away. Each texel
// holds its seed's pixel centre (xy) and 1 in z when it knows one.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Jump {
    step: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: Jump;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var source: texture_2d<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let here = in.position.xy;
    let size = vec2<f32>(textureDimensions(source));
    var best = vec4<f32>(0.0);
    var nearest = 1.0e20;
    for (var n = 0; n < 9; n++) {
        let at = here + vec2<f32>(f32(n % 3 - 1), f32(n / 3 - 1)) * params.step;
        if any(at < vec2<f32>(0.0)) || any(at >= size) {
            continue;
        }
        let known = textureLoad(source, vec2<i32>(at), 0);
        if known.z > 0.5 {
            let away = distance(known.xy, here);
            if away < nearest {
                nearest = away;
                best = known;
            }
        }
    }
    return best;
}
