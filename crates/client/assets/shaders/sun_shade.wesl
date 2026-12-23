// The sun's or brightest moon's shadow on a site's surfaces (shadows plan PR
// 2, `dungeon_map/sun_shadows.rs`): one directional light giving no light of
// its own, only its shadow map, thrown by copies the camera doesn't draw.

import bevy_pbr::render::{
    mesh_view_bindings::{lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    shadows::fetch_directional_shadow,
};

// Faces turned nearly along the light darken over this much of their turn, so
// round things have no hard line down them.
const GRAZING: f32 = 0.12;

// How far a place is in the shadow, 0 to 1: all of it facing away from the
// light, none with no light throwing shadows (the light may not have fitted:
// WebGL 2 takes one a view). Whatever is within `clear` of it towards the light
// (world units) doesn't shade it: 0 for what never casts as it is drawn.
fn shaded(at: vec4<f32>, normal: vec3<f32>, on_screen: vec2<f32>, clear: f32) -> f32 {
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let flags = lights.directional_lights[i].flags;
        if (flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) == 0u {
            continue;
        }
        let from_world = view.view_from_world;
        let depth = dot(
            vec4<f32>(from_world[0].z, from_world[1].z, from_world[2].z, from_world[3].z),
            at,
        );
        let towards = lights.directional_lights[i].direction_to_light;
        let start = vec4<f32>(at.xyz + towards * clear, at.w);
        let lit = fetch_directional_shadow(i, start, normal, depth, on_screen);
        return 1.0 - lit * smoothstep(0.0, GRAZING, dot(normal, towards));
    }
    return 0.0;
}
