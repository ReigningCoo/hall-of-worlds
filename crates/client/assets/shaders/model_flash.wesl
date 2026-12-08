// A creature model's piece while a blow on one place of it flashes
// (view3d/token/flash/material.rs): unlit, the whole of it a duller red, and the
// vertices of the place struck (their body part, `Vertex_BodyPart`, among `parts`
// and inside the box from `low` to `high`, in the model's millimetres) the bright one.

// Skinned (`SKINNED`): moved by the model's joints, while the place is still found
// by where each vertex is at rest.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::skinning;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// 80 bytes, a multiple of 16 as WebGL 2 needs.
struct Flash {
    dull: vec4<f32>,
    bright: vec4<f32>,
    // A bit per body part: part n is bit n % 32 of word n / 32.
    parts: vec4<u32>,
    low: vec4<f32>,
    high: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> flash: Flash;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) part: u32,
    @if(SKINNED)
    @location(2) joint_indices: vec4<u32>,
    @if(SKINNED)
    @location(3) joint_weights: vec4<f32>,
}

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) local: vec3<f32>,
    @location(1) @interpolate(flat) part: u32,
}

@vertex
fn vertex(in: Vertex) -> Out {
@if(SKINNED)
    let world_from_local = skinning::skin_model(in.joint_indices, in.joint_weights, in.instance_index);
@else
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let local = vec4<f32>(in.position, 1.0);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, local).xyz;
    var out: Out;
    out.clip = position_world_to_clip(world);
    out.local = in.position;
    out.part = in.part;
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let word = flash.parts[min(in.part / 32u, 3u)];
    let tagged = ((word >> (in.part % 32u)) & 1u) == 1u;
    let inside = all(in.local >= flash.low.xyz) && all(in.local <= flash.high.xyz);
    if tagged && inside {
        return flash.bright;
    }
    return flash.dull;
}
