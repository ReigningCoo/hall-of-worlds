// The crystal on the Astrolabe's panel (astrolabe/panel/crystal.rs), looked
// straight into: `crystal_look.wesl`'s in the golden ring, glowing gold round it
// while it shows a real gate or something answers, less for a broken gate, and
// not at all for none.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import super::crystal_look::{Crystal, Looking, crystal_colour};
import super::ease::eased;

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> crystal: Crystal;
@group(1) @binding(1) var planet: texture_2d<f32>;
@group(1) @binding(2) var planet_sampler: sampler;

// How far out the crystal goes, then the ring with its black edges, in halves
// of the node; the glow fades out from there to the node's edge.
const CRYSTAL: f32 = 0.78;
const RING: f32 = 0.88;
const LINE: f32 = 0.018;
const GOLD: vec3<f32> = vec3<f32>(0.806, 0.515, 0.089);
const GLOW: vec3<f32> = vec3<f32>(1.0, 0.55, 0.08);

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let from_middle = (in.uv * 2.0 - 1.0) * vec2<f32>(1.0, -1.0);
    let out = length(from_middle);
    let pixel = 2.0 / min(in.size.x, in.size.y);

    var looking: Looking;
    looking.at = from_middle / CRYSTAL;
    looking.pixel = pixel / CRYSTAL;
    looking.way = vec3<f32>(0.0, 0.0, -1.0);
    looking.glint = 0.0;
    looking.now = globals.time;
    let inside = crystal_colour(crystal, planet, planet_sampler, looking);

    // The ring, rounded: lit from above, and black either side of it.
    let across = (out - (CRYSTAL + RING) * 0.5) / ((RING - CRYSTAL) * 0.5);
    let up = from_middle.y / max(out, 0.001);
    let ring = GOLD * (0.75 + 0.35 * up * across + 0.3 * (1.0 - across * across));
    let on_line = min(abs(out - CRYSTAL), abs(out - RING));
    let line = 1.0 - smoothstep(LINE - pixel, LINE, on_line);
    var colour = mix(inside, ring, smoothstep(CRYSTAL - pixel, CRYSTAL, out));
    colour = mix(colour, vec3<f32>(0.0), line);

    let solid = 1.0 - smoothstep(RING + LINE - pixel, RING + LINE, out);
    let breath = 1.0 + 0.12 * sin(globals.time * 1.1) * step(0.00001, crystal.look.x);
    let whole = max(crystal.look.y, crystal.look.w) * (1.0 - 0.8 * eased(crystal.smear, globals.time));
    let fading = 1.0 - smoothstep(RING, 1.0, out);
    let glow = fading * whole * breath;
    return vec4<f32>(mix(GLOW, colour, solid), max(solid, glow));
}
