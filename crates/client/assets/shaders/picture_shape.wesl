// The shape of item pictures' models (item_art/shape.rs), for the lines inside them:
// red and green which way it faces across and up the picture, blue how near it is,
// alpha which material it is. The image is sRGB, as WebGL 2 needs, so the numbers are
// written as if they were its colours already (picture_edge.wesl reads them back).

import bevy_pbr::render::forward_io::VertexOutput;
import super::picture_view::in_picture;

struct Shape {
    place: vec4<f32>,
    made_of: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shape: Shape;

// How much of a picture's own space fits between the nearest and furthest.
const DEEP: f32 = 4.0;

fn as_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, c <= vec3(0.04045));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var facing = in_picture(normalize(in.world_normal));
    if !front {
        facing = -facing;
    }
    let near = in_picture((in.world_position.xyz - shape.place.xyz) / shape.place.w).z;
    let numbers = clamp(vec3(facing.xy * 0.5 + 0.5, near / DEEP + 0.5), vec3(0.0), vec3(1.0));
    return vec4(as_linear(numbers), shape.made_of.x / 255.0);
}
