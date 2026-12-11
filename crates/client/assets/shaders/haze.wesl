// Heat haze over lava (owner, 2026-12-11): a sheet over the lava in sight
// showing what is behind it, taken from the copy of the screen Bevy makes for
// transmissive materials, moved a little by ripples rising through the air.
// See docs/context/client/dungeon_map.md.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings as view_bindings,
};
import super::liquid::gradient_noise;

// A cell's size in world units (`CELL_SIZE`).
const CELL: f32 = 24.0;
const TAU: f32 = 6.2831853;
// Seconds each ripple takes to pass: each divides an hour, so nothing jumps
// when Bevy's clock wraps.
const PERIOD_A: f32 = 1.5;
const PERIOD_B: f32 = 2.25;
const PERIOD_C: f32 = 3.6;
// How much the ripples' lines wander, and over how far (in cells).
const WANDER: f32 = 3.0;
const WANDER_SCALE: f32 = 1.3;
// Hot air's faint warmth over what is seen through it, where the haze is
// strongest.
const WARMTH: vec3<f32> = vec3<f32>(1.08, 1.0, 0.9);

@if(VIEW_TRANSMISSION_TEXTURE)
fn haze_fragment(in: VertexOutput, world_shift: vec2<f32>, bend: f32) -> FragmentOutput {
    // The sheet's own strength here: 1 at the lava, less higher up.
    let strength = in.uv.x;
    // On the level's own count (not the drawing origin's), in cells.
    let shifted = in.world_position.xyz + vec3<f32>(world_shift.x, 0.0, world_shift.y);
    let at = shifted / CELL;
    let seconds = view_bindings::globals.time;
    let wander = gradient_noise(at.xz * WANDER_SCALE + vec2<f32>(0.0, at.y)) * WANDER;
    // Rising: each ripple's lines climb (`at.y` grows) as time goes on.
    let a = sin(dot(at, vec3<f32>(9.0, 14.0, -7.0)) + wander - TAU * seconds / PERIOD_A);
    let b = sin(dot(at, vec3<f32>(-6.0, 10.0, 11.0)) - wander - TAU * seconds / PERIOD_B);
    let c = sin(dot(at, vec3<f32>(13.0, 7.0, 5.0)) + wander * 0.5 - TAU * seconds / PERIOD_C);
    let wobble = vec2<f32>(a + 0.5 * c, b - 0.5 * c) / 1.5;
    // Across the screen and up it, so the bend is the same from any side.
    let right = view_bindings::view.world_from_view[0].xyz;
    let up = view_bindings::view.world_from_view[1].xyz;
    let moved = in.world_position.xyz + (right * wobble.x + up * wobble.y) * bend * strength;
    let clip = view_bindings::view.clip_from_world * vec4<f32>(moved, 1.0);
    let place = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
    let behind = textureSampleLevel(
        view_bindings::view_transmission_texture,
        view_bindings::view_transmission_sampler,
        place,
        0.0,
    );
    var out: FragmentOutput;
    out.color = vec4<f32>(mix(behind.rgb, behind.rgb * WARMTH, strength), 1.0);
    return out;
}
