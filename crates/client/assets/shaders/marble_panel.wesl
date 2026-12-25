// The marble behind the Astrolabe's panel (astrolabe/panel/marble.rs): the
// gates' own (`veins.wesl`), lying flat, its mithril veins plain silver lines
// that keep still, so writing on it reads easily.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import super::veins::{hair_field, marble, vein_field};

struct Panel {
    // The stone's own colour.
    stone: vec4<f32>,
}

@group(1) @binding(0) var<uniform> panel: Panel;

// How many cells of stone it is across, and how wide the lines are, in pixels.
const ACROSS: f32 = 1.3;
const VEIN: f32 = 1.3;
const HAIR: f32 = 0.6;
const SILVER: vec3<f32> = vec3<f32>(0.5, 0.55, 0.64);

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * vec2<f32>(1.0, in.size.y / in.size.x) * ACROSS;
    let field = vein_field(p) - 0.5;
    let hair = hair_field(p) - 0.5;
    let change = fwidth(field);
    let slope = max(length(vec2<f32>(dpdx(field), dpdy(field))), 0.0002);
    let hair_slope = max(length(vec2<f32>(dpdx(hair), dpdy(hair))), 0.0002);
    // The panel's edge is drawn under this: its left, top, right and bottom,
    // in pixels.
    let at = in.uv * in.size;
    if any(at < in.border_widths.xy) || any(in.size - at < in.border_widths.zw) {
        discard;
    }
    let vein = 1.0 - smoothstep(VEIN * 0.4, VEIN, abs(field) / slope);
    let fine = 1.0 - smoothstep(HAIR * 0.4, HAIR, abs(hair) / hair_slope);
    let stone = panel.stone.rgb * mix(vec3<f32>(0.9), marble(p, field, change), 0.35);
    let colour = mix(stone, SILVER, clamp(vein * 0.55 + fine * 0.25, 0.0, 1.0));
    return vec4<f32>(colour, 1.0);
}
