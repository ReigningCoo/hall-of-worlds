// The jump flood's seeds (`radiance/jump_flood.rs`): every filled scene pixel
// (alpha over 0.5: a wall, a thing or a light) knows itself as the nearest, and so does the
// sky's edge beside open floor under a roof (alpha `SKY`), so rays slow down
// to find it there (`cascade.wesl`); the rest nothing.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var scene: texture_2d<f32>;

// A scene pixel's alpha: under the sky over this, blocking over 0.5.
const SKY: f32 = 0.1;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let found = textureLoad(scene, pixel, 0);
    if found.a > 0.5 {
        return vec4<f32>(in.position.xy, 1.0, 1.0);
    }
    if found.a > SKY {
        let most = vec2<i32>(textureDimensions(scene)) - vec2<i32>(1);
        for (var side = 0; side < 4; side++) {
            let way = vec2<i32>(side % 2, side / 2) * 2 - vec2<i32>(1);
            var offset = vec2<i32>(way.x, 0);
            if side >= 2 {
                offset = vec2<i32>(0, way.y);
            }
            let beside = textureLoad(scene, clamp(pixel + offset, vec2<i32>(0), most), 0).a;
            if beside <= SKY {
                return vec4<f32>(in.position.xy, 1.0, 1.0);
            }
        }
    }
    return vec4<f32>(0.0);
}
