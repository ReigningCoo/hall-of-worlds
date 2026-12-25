// What is hidden behind something else, drawn through it in one colour (see
// docs/context/client/view3d.md, "X-ray"). The pipeline (view3d/token/xray.rs)
// only lets through what is further away than what is already drawn, so this
// shader just fills: the colour, cut out by a picture's alpha if it has one.
// White (doors, stairs, bags) dims with radiance's light round the player.

import bevy_pbr::render::forward_io::VertexOutput;
import super::radiance::packing::read;

// 32 bytes: WebGL 2 needs a multiple of 16.
struct Xray {
    colour: vec4<f32>,
    // `x` 1 while it dims with the light round the player.
    lit: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> xray: Xray;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;
// Radiance's place (`model_light.wesl`'s texels, and a fifth: where the
// player is) and light.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var place: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var radiance_light: texture_2d<f32>;

// How much of a picture's pixel must be there to count, as the pictures' own
// alpha cut-out.
const CUT: f32 = 0.5;

// The dull light everywhere, as `sight_mask.wesl`'s.
const AMBIENT_LIGHT: f32 = 0.1;
// How far from the player the light is read, in world units (half a cell),
// and in how many places round them.
const ROUND: f32 = 12.0;
const PLACES: i32 = 8;

// Radiance's light at the texel under `at` (world `x`, `z`).
fn light_at(at: vec2<f32>, packed: bool) -> vec3<f32> {
    let first = textureLoad(place, vec2<i32>(0, 0), 0);
    let size = vec2<i32>(textureDimensions(radiance_light));
    let texel = vec2<i32>(floor((at - first.xy) * first.zw * vec2<f32>(size)));
    let inside = clamp(texel, vec2<i32>(0), size - vec2<i32>(1));
    return read(textureLoad(radiance_light, inside, 0).rgb, packed);
}

// How brightly lit it is round the player, 0 to 1: the average of where they
// are and of the places round them, never quite dark, as no surface is.
fn round_player() -> f32 {
    let packed = textureLoad(place, vec2<i32>(1, 0), 0).w > 0.5;
    let least = textureLoad(place, vec2<i32>(2, 0), 0).y;
    let player = textureLoad(place, vec2<i32>(4, 0), 0).xy;
    var sum = light_at(player, packed);
    for (var i = 0; i < PLACES; i++) {
        let turn = f32(i) / f32(PLACES) * 6.2831853;
        sum += light_at(player + vec2<f32>(cos(turn), sin(turn)) * ROUND, packed);
    }
    let light = sum / f32(PLACES + 1);
    let strongest = max(max(light.r, light.g), max(light.b, least));
    return min(AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * strongest, 1.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Without a picture this samples Bevy's white stand-in, which is all there.
    var alpha = 1.0;
    @if(VERTEX_UVS_A) {
        alpha = textureSample(picture, picture_sampler, in.uv).a;
    }
    if alpha < CUT {
        discard;
    }
    var colour = xray.colour;
    if xray.lit.x > 0.5 {
        colour = vec4<f32>(colour.rgb * round_player(), colour.a);
    }
    return colour;
}
