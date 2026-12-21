// Grass blades' vertex stage. Their fragment stage is every surface's
// (`sight_mask.wesl`): cut at the edge of sight, lit by radiance as the ground.
// Here, blades whose rank is past the share kept at the camera's distance
// collapse onto their root, so zooming out draws fewer; the rest bend in the
// wind and lean away from creatures standing in them (`wind.wesl`). See
// docs/context/client/dungeon_map.md (grass). Nothing here affects the game.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};
import super::mask_params::mask;
import super::wind::blade_push;

// What each blade's vertex holds (`dungeon_map/grass/blades.rs`).
struct Blade {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // Up, so the mask is read where the blade stands and it is lit as a top.
    @location(1) normal: vec3<f32>,
    // How far up the blade (0 root, 1 tip) and its rank for thinning (0 to 1).
    @location(2) along: vec2<f32>,
    // Which way the blade leans (radians); the wind bends it on top.
    @location(3) facing: vec2<f32>,
    @location(5) color: vec4<f32>,
    // The blade's root, so all its vertices thin together.
    @location(8) root: vec3<f32>,
}

// The share of blades kept at `distance` world units from the camera.
fn kept_at(distance: f32) -> f32 {
    let span = max(mask.grass.z - mask.grass.y, 1.0);
    let t = clamp((distance - mask.grass.y) / span, 0.0, 1.0);
    return mix(1.0, mask.grass.w, t);
}

@vertex
fn vertex(in: Blade) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let root = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(in.root, 1.0));
    var place = in.position;
    if in.along.y > kept_at(length(view.world_position - root.xyz)) {
        place = in.root;
    }
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(place, 1.0));
    let share = in.along.x;
    if share > 0.01 && place.y != in.root.y {
        out.world_position = vec4<f32>(bent(out.world_position.xyz, root.xyz, share), 1.0);
    }
    out.position = position_world_to_clip(out.world_position.xyz);
    @if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    @if(VERTEX_UVS_A)
    out.uv = in.along;
    // The fragment stage takes `uv_b.x` as the ground under a top: the blade's
    // own height, so no blade counts as raised above the ground's mask.
    @if(VERTEX_UVS_B)
    out.uv_b = vec2<f32>(out.world_position.y, in.facing.x);
    @if(VERTEX_COLORS)
    out.color = in.color;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = in.instance_index;
    return out;
}

// Where a vertex `share` of the way up a blade rooted at `root` is drawn,
// bent over by the wind and creatures: more towards the tip, and lower as
// the blade lies over, keeping about its length.
fn bent(place: vec3<f32>, root: vec3<f32>, share: f32) -> vec3<f32> {
    let height = max((place.y - root.y) / share, 0.01);
    let push = blade_push(root.xz, height);
    let over = min(length(push) / height, 0.95);
    let curve = share * share;
    let drop = height * (1.0 - sqrt(1.0 - over * over)) * curve;
    return vec3<f32>(place.x + push.x * curve, place.y - drop, place.z + push.y * curve);
}
