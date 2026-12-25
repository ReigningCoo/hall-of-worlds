// The crystal of the Astrolabe in the inn's foyer (astrolabe/crystal.rs), seen
// from wherever the camera is: what is in it is `crystal_look.wesl`'s.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};
import super::crystal_look::{BENDS, Crystal, Looking, crystal_colour};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> crystal: Crystal;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var planet: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var planet_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var looking: Looking;
    looking.at = in.uv;
    looking.pixel = max(length(dpdx(in.uv)), length(dpdy(in.uv)));
    looking.now = globals.time;
    // The window's own ways in the world: right along the wall, up its face.
    let face = normalize(in.world_normal);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), face));
    let up = cross(face, right);
    let from_eye = normalize(in.world_position.xyz - view.world_position);
    let towards = vec3<f32>(dot(from_eye, right), dot(from_eye, up), dot(from_eye, face));
    looking.way = refract(towards, vec3<f32>(0.0, 0.0, 1.0), BENDS);
    looking.glint = pow(max(1.0 + towards.z, 0.0), 3.0) * 0.2;
    return vec4<f32>(crystal_colour(crystal, planet, planet_sampler, looking), 1.0);
}
