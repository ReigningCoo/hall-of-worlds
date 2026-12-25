// The edge of a boss's health bar, in the node's border: from the outside in,
// 2 pixels of black, 3 of rough metal and 1 of black, at interface size 1.
// The metal's two sides are jagged: each stretch along the edge has its own
// place for them, joined by straight lines, and its own shine, as beaten metal
// has. The top and left are lit, the bottom and right in shade.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Edge {
    // The metal's colour (linear); w unused.
    metal: vec4<f32>,
}

@group(1) @binding(0) var<uniform> edge: Edge;

// The border's whole width, as `health_bars/edge.rs` has it.
const WIDTH: f32 = 6.0;
// How deep the metal begins and ends.
const BEGINS: f32 = 2.0;
const ENDS: f32 = 5.0;
// How far each side of it strays, at most.
const OUTER_JAG: f32 = 0.9;
const INNER_JAG: f32 = 0.6;
// How long a stretch is.
const STRETCH: f32 = 2.5;

// 0 to 1 from a whole number: the same for the same one.
fn chance(n: f32) -> f32 {
    return fract(sin(n * 12.9898) * 43758.547);
}

// -1 to 1 along the edge, in straight lines between stretches' ends.
fn jag(along: f32, side: f32) -> f32 {
    let at = along / STRETCH;
    let start = floor(at);
    let a = chance(start + side);
    let b = chance(start + 1.0 + side);
    return mix(a, b, at - start) * 2.0 - 1.0;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // In interface pixels, whatever the interface's size.
    let scale = max(in.border_widths.x / WIDTH, 0.01);
    let size = in.size / scale;
    let at = in.uv * size;
    let depths = vec4(at.x, at.y, size.x - at.x, size.y - at.y);
    let depth = min(min(depths.x, depths.y), min(depths.z, depths.w));
    if depth > WIDTH {
        discard;
    }
    // How far along the edge, by the nearest side, and how lit that side is.
    var along: f32;
    var lit: f32;
    if depth == depths.y {
        along = at.x;
        lit = 1.0;
    } else if depth == depths.x {
        along = at.y + 400.0;
        lit = 0.85;
    } else if depth == depths.z {
        along = at.y + 600.0;
        lit = 0.6;
    } else {
        along = at.x + 800.0;
        lit = 0.5;
    }
    let begins = BEGINS + OUTER_JAG * jag(along, 0.0);
    let ends = ENDS + INNER_JAG * jag(along, 5000.0);
    // Softened over a real pixel.
    let soft = 0.5 / scale;
    let metal = smoothstep(begins - soft, begins + soft, depth)
        * (1.0 - smoothstep(ends - soft, ends + soft, depth));
    let shine = lit * (0.75 + 0.5 * chance(floor(along / STRETCH) + 9000.0));
    return vec4(edge.metal.rgb * shine * metal, 1.0);
}
