// Radiance cascades' debug view (`radiance/show.rs`): a pass's picture over
// the window, texel by texel. Mode 1 draws what blocks (alpha) blue under
// the scene's colours; mode 2 the jump flood's distance as grey.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Show {
    mode: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: Show;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;

// Pixels of distance shown as full white.
const FAR: f32 = 64.0;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let place = min(in.uv * size, size - 1.0);
    let found = textureLoad(picture, vec2<i32>(place), 0);
    var colour = found.rgb;
    if params.mode > 1.5 {
        let away = distance(found.xy, floor(place) + 0.5) * found.z;
        colour = vec3<f32>(min(away / FAR, 1.0));
    } else if params.mode > 0.5 {
        colour += vec3<f32>(0.0, 0.0, 0.35) * found.a;
    }
    return vec4<f32>(colour, 1.0);
}
