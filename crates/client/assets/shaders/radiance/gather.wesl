// Radiance cascades' gather (`radiance/light.rs`): a light texel per cascade
// 0 probe, its directions averaged, times the gain, at least `least`; alpha
// is 1 under the sky, 0 under a roof, as cascade 0 has it.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::packing::{read, store};

struct Gather {
    tile: vec2<f32>,
    gain: f32,
    least: f32,
    // 1 when light is kept in 8 bits (`packing.wesl`); three spare, 32 bytes.
    packed: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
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
        sum += read(textureLoad(cascade, texel, 0).rgb, params.packed > 0.5);
    }
    let light = max(sum / f32(max(rays, 1)) * params.gain, vec3<f32>(params.least));
    let under_sky = textureLoad(cascade, probe * tile, 0).a;
    return vec4<f32>(store(light, params.packed > 0.5), under_sky);
}
