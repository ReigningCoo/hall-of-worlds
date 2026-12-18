// The jump flood's seeds (`radiance/jump_flood.rs`): every filled scene pixel
// (alpha 1: a wall or a light) knows itself as the nearest; the rest nothing.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var scene: texture_2d<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let found = textureLoad(scene, vec2<i32>(in.position.xy), 0);
    if found.a > 0.5 {
        return vec4<f32>(in.position.xy, 1.0, 1.0);
    }
    return vec4<f32>(0.0);
}
