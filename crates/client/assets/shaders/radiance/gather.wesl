// Radiance cascades' gather (`radiance/light.rs`): a light texel per cascade
// 0 probe, its directions averaged, times the gain, at least `least`.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Gather {
    tile: vec2<f32>,
    gain: f32,
    least: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: Gather;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var cascade: texture_2d<f32>;

// The most rays cascade 0 may have.
const MOST_RAYS: i32 = 16;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let probe = vec2<i32>(in.position.xy);
    let tile = vec2<i32>(params.tile);
    let rays = tile.x * tile.y;
    var sum = vec3<f32>(0.0);
    for (var ray = 0; ray < MOST_RAYS; ray++) {
        if ray >= rays {
            break;
        }
        let texel = probe * tile + vec2<i32>(ray % tile.x, ray / tile.x);
        sum += textureLoad(cascade, texel, 0).rgb;
    }
    let light = max(sum / f32(max(rays, 1)) * params.gain, vec3<f32>(params.least));
    return vec4<f32>(light, 1.0);
}
