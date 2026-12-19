// A light's disc in radiance's scene (`radiance/disc_material.rs`), drawn
// on a square a scene pixel wider than it all round: each pixel glows by how
// much of it the disc covers, so a moving light slides smoothly across the
// pixels instead of jumping from one to the next. Any pixel it touches
// blocks, as a light does; the rest of the square is left alone.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::packing::store;

struct Disc {
    glow: vec4<f32>,
    // The disc's radius and a scene pixel, both as shares of the square's
    // side; 1 when light is kept in 8 bits (`packing.wesl`); one spare.
    radius: f32,
    pixel: f32,
    packed: f32,
    spare_b: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> disc: Disc;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let away = length(in.uv - vec2<f32>(0.5));
    let covered = clamp((disc.radius - away) / disc.pixel + 0.5, 0.0, 1.0);
    if covered <= 0.0 {
        discard;
    }
    return vec4<f32>(store(disc.glow.rgb * covered, disc.packed > 0.5), 1.0);
}
