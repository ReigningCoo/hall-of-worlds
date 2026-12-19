// Radiance cascades' bounces (`radiance/bounce.rs`): the scene with each wall
// giving back, in its colour, the brightest light found just beside it last
// frame. Lights and empty floor pass through as they are. Last frame's light
// was made over last frame's area: read at the same world place, dark outside.
// Beside a wall under the sky the sky's own light is left out: a sunlit wall
// would otherwise glow on its inner side too, lighting rooms through it.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::packing::{read, store};

struct Bounce {
    now_min: vec2<f32>,
    now_size: vec2<f32>,
    last_min: vec2<f32>,
    last_size: vec2<f32>,
    bounce: f32,
    // The sky's light on open ground.
    sky_r: f32,
    sky_g: f32,
    sky_b: f32,
    // 1 when light is kept in 8 bits (`packing.wesl`); 64 bytes in all.
    packed: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: Bounce;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var raw: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var albedo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var light: texture_2d<f32>;

// How far beside a wall its light is looked for, in scene pixels.
const BESIDE: f32 = 3.0;
// A scene pixel's alpha: under the sky over this, blocking over 0.5.
const SKY: f32 = 0.1;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let found = textureLoad(raw, pixel, 0);
    if found.a < 0.5 || max(found.r, max(found.g, found.b)) > 0.0 {
        return found;
    }
    let scene = vec2<f32>(textureDimensions(raw));
    let probes = vec2<f32>(textureDimensions(light));
    let most_texel = vec2<i32>(probes) - vec2<i32>(1);
    var most = vec3<f32>(0.0);
    if any(params.last_size <= vec2<f32>(0.0)) {
        return found;
    }
    for (var side = 0; side < 4; side++) {
        let way = vec2<f32>(vec2<i32>(side % 2, side / 2) * 2 - vec2<i32>(1));
        for (var axis = 0; axis < 2; axis++) {
            var offset = vec2<f32>(way.x, 0.0);
            if axis == 1 {
                offset = vec2<f32>(0.0, way.y);
            }
            // The same world place in last frame's light.
            let now = (in.position.xy + offset * BESIDE) / scene;
            let world = params.now_min + now * params.now_size;
            let then = (world - params.last_min) / params.last_size;
            if any(then < vec2<f32>(0.0)) || any(then >= vec2<f32>(1.0)) {
                continue;
            }
            let texel = clamp(vec2<i32>(then * probes), vec2<i32>(0), most_texel);
            var found_light = read(textureLoad(light, texel, 0).rgb, params.packed > 0.5);
            let beside = vec2<i32>(in.position.xy + offset * BESIDE);
            let most_pixel = vec2<i32>(scene) - vec2<i32>(1);
            let there = textureLoad(raw, clamp(beside, vec2<i32>(0), most_pixel), 0).a;
            if there > SKY && there <= 0.5 {
                let sky = vec3<f32>(params.sky_r, params.sky_g, params.sky_b);
                found_light = max(found_light - sky, vec3<f32>(0.0));
            }
            most = max(most, found_light);
        }
    }
    let colour = textureLoad(albedo, pixel, 0).rgb;
    return vec4<f32>(store(colour * most * params.bounce, params.packed > 0.5), 1.0);
}
