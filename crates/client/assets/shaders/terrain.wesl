// The world map's terrain: the standard lit material, darkened under clouds,
// plus moving water and vegetation. See docs/context/client/world_map.md.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Sky {
    origin_a: vec2<f32>,
    origin_b: vec2<f32>,
    extent: f32,
    // How far between the moments when written, and Bevy's clock then.
    blend_from: f32,
    written: f32,
    // The sea as drawn; the cloud base (alpha) is measured from it.
    sea_level: f32,
    half: f32,
    right: vec2<f32>,
    towards: vec2<f32>,
    centre: vec2<f32>,
    light: vec4<f32>,
    shown: vec4<f32>,
    still: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sky: Sky;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var sky_a: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var sky_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var sky_b: texture_2d<f32>;

// How far from the first moment of the sky to the second, now: from when the
// material was written, by Bevy's clock, so it needn't change every frame
// (`world_map/sky/update.rs`).
fn blend_now() -> f32 {
    var since = globals.time - sky.written;
    // Bevy's clock wraps (`still.w` seconds).
    if since < 0.0 {
        since += sky.still.w;
    }
    return clamp(sky.blend_from + since * sky.still.z, 0.0, 1.0);
}

// The sky here: two moments of it, faded between so it changes smoothly.
fn sky_at(place: vec2<f32>) -> vec4<f32> {
    return mix(
        textureSample(sky_a, sky_sampler, (place - sky.origin_a) / sky.extent),
        textureSample(sky_b, sky_sampler, (place - sky.origin_b) / sky.extent),
        blend_now(),
    );
}

// Whether a place is outside the window of terrain on show (`ViewSquare`): the
// terrain is drawn in whole chunks reaching past it, so this cuts it to the
// window, exactly. The same test is in terrain_prepass.wesl, for shadows.
fn outside_window(place: vec2<f32>) -> bool {
    let from_centre = place - sky.centre;
    return abs(dot(from_centre, sky.right)) > sky.half
        || abs(dot(from_centre, sky.towards)) > sky.half;
}

// How much a full cloud darkens the ground straight below it.
const SHADOW: f32 = 0.2;

// Drawn units above the sea at an alpha of 1: `BASE_SPAN` in
// `world_map/sky/base.rs`.
const BASE_SPAN: f32 = 51.0;
// Ground in the cloud is fogged from this far below the cloud base, fully
// this far above it, in drawn units (`shared::weather`'s hill fog: 100 m and
// 200 m), and at most this much in full cover.
const FOG_BELOW: f32 = 1.0;
const FOG_ABOVE: f32 = 2.0;
const MOST_FOG: f32 = 0.6;
// How deep the cloud is in full cover, in drawn units (1,000 m), and how far
// below its top it thins out: peaks higher still rise clear of it.
const CLOUD_DEPTH: f32 = 10.0;
const TOP_THINS: f32 = 3.0;
// The cloud's colour, as the sheet's when it isn't raining.
const FOG_COLOUR: vec3<f32> = vec3<f32>(0.9, 0.92, 0.95);

// Round the player the ground is lightened, in grid units: fully out to one world
// map chunk, then fading away. Added after lighting, so shadows don't matter.
const GLOW_FULL: f32 = 64.0;
const GLOW_END: f32 = 96.0;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// Smooth gradient noise, about 0..1: random slopes at whole coordinates, which
// shows the grid much less than random values there would.
fn slope_at(cell: vec2<f32>, offset: vec2<f32>) -> f32 {
    let angle = hash(cell) * 6.2831853;
    return dot(vec2<f32>(cos(angle), sin(angle)), offset);
}

fn smooth_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let value = mix(
        mix(slope_at(cell, f), slope_at(cell + vec2<f32>(1.0, 0.0), f - vec2<f32>(1.0, 0.0)), u.x),
        mix(slope_at(cell + vec2<f32>(0.0, 1.0), f - vec2<f32>(0.0, 1.0)), slope_at(cell + vec2<f32>(1.0, 1.0), f - vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
    return clamp(0.5 + value * 0.9, 0.0, 1.0);
}

// A turn of the coordinates between layers, so grid lines don't show.
const TURN: mat2x2<f32> = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);

// How far apart tree crowns are, in grid units.
const CROWN: f32 = 2.6;
// How strongly crowns and grass tilt the light.
const CROWN_BUMP: f32 = 1.1;
const GRASS_BUMP: f32 = 0.3;
// Grass tufts per grid unit, a little longer one way than the other.
const GRASS_SCALE: vec2<f32> = vec2<f32>(0.9, 0.6);

struct Canopy {
    // 0 in the gaps between crowns, 1 at the top of one.
    height: f32,
    // Which way, and how fast, it rises.
    slope: vec2<f32>,
    // A random number for the crown on top here.
    tint: f32,
}

// The tops of the trees: rounded crowns on a jittered grid, conical where
// `narrow`. Thin woods lose crowns one at a time, so their edges are ragged.
fn canopy_at(place: vec2<f32>, trees: f32, narrow: f32) -> Canopy {
    let at = place / CROWN;
    let cell = floor(at);
    var best = Canopy(0.0, vec2<f32>(0.0), 0.5);
    for (var dz = -1.0; dz <= 1.0; dz += 1.0) {
        for (var dx = -1.0; dx <= 1.0; dx += 1.0) {
            let other = cell + vec2<f32>(dx, dz);
            let chance = hash(other + vec2<f32>(7.0, 3.0));
            let present = smoothstep(chance * 0.85, chance * 0.85 + 0.12, trees);
            if present <= 0.0 {
                continue;
            }
            let centre = other + 0.15 + 0.7 * vec2<f32>(hash(other), hash(other + vec2<f32>(19.0, 41.0)));
            let radius = mix(0.75, 1.05, hash(other + vec2<f32>(53.0, 11.0))) * mix(1.0, 0.75, narrow);
            let offset = (at - centre) / radius;
            let distance = length(offset);
            if distance >= 1.0 {
                continue;
            }
            let height = present * mix(1.0 - distance * distance, 1.0 - distance, narrow);
            if height > best.height {
                // Per grid unit rather than per crown.
                let rise = mix(2.0 * offset, offset / max(distance, 0.05), narrow) * present / (radius * CROWN);
                best = Canopy(height, -rise, chance);
            }
        }
    }
    return best;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    if outside_window(in.world_position.xz) {
        discard;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );

    let place = in.world_position.xyz;
    let above = sky_at(place.xz);
    // How many grid units one pixel covers (taken here, as `fwidth` can't be
    // used inside a branch that differs from pixel to pixel).
    let pixel = length(fwidth(place.xz));

    var colour = pbr_input.material.base_color.rgb;

    // Vertex alpha below 1 marks water.
    var water = 0.0;
    @if(VERTEX_COLORS) {
        water = 1.0 - in.color.a;
    }
    if water > 0.001 {
        // Two layers of slow ripples, rougher and greyer under a storm. They
        // move at one speed everywhere and always: a speed that differs from
        // place to place, times a clock that has run for long, tears the
        // pattern into fine lines.
        let rough = above.g;
        // Still with Reduce Motion (`still.y` 0).
        let time = globals.time * sky.still.y;
        let wrapped = place.xz % 4096.0;
        let small = smooth_noise(TURN * wrapped / 6.0 + vec2<f32>(time * 0.055, time * 0.035));
        let large = smooth_noise(TURN * TURN * wrapped / 19.0 - vec2<f32>(time * 0.025, time * -0.015));
        let ripple = small * 0.55 + large * 0.45;
        let strength = 0.16 + 0.4 * rough;
        var moving = colour * (1.0 + (ripple - 0.5) * 2.0 * strength);
        moving += vec3<f32>(smoothstep(0.68, 0.8, ripple) * (0.04 + 0.1 * rough));
        let grey = vec3<f32>(dot(moving, vec3<f32>(0.3, 0.6, 0.1)));
        moving = mix(moving, grey, rough * 0.4);
        colour = mix(colour, moving, water);
    }

    // Vegetation: x trees, y low growth, then how narrow and how lush the trees.
    var cover = vec4<f32>(0.0);
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        cover = vec4<f32>(in.uv, in.uv_b);
    }
    // Foliage off leaves the ground's own colour.
    if water <= 0.001 && cover.x + cover.y > 0.001 && sky.shown.w > 0.5 {
        let wrapped = place.xz % 4096.0;
        var bump = vec2<f32>(0.0);

        // Fine detail fades out before it gets near pixel size, or it shimmers.
        let grass_detail = 1.0 - smoothstep(0.5, 1.5, pixel);
        let grass = smooth_noise(TURN * wrapped * GRASS_SCALE);
        let tufts = smooth_noise(TURN * TURN * wrapped / 5.0);
        colour *= 1.0 + cover.y * ((grass - 0.5) * 0.3 * grass_detail + (tufts - 0.5) * 0.3);
        if grass_detail > 0.0 {
            let east = smooth_noise(TURN * (wrapped + vec2<f32>(0.5, 0.0)) * GRASS_SCALE);
            let south = smooth_noise(TURN * (wrapped + vec2<f32>(0.0, 0.5)) * GRASS_SCALE);
            bump += vec2<f32>(east - grass, south - grass) * 2.0 * GRASS_BUMP * cover.y * grass_detail;
        }

        if cover.x > 0.001 {
            let crown_detail = 1.0 - smoothstep(0.5, 1.2, pixel / CROWN);
            let canopy = canopy_at(wrapped, cover.x, cover.z);
            // Rainforest canopy rises and falls in big uneven lumps.
            let lumps = smooth_noise(TURN * wrapped / 11.0);
            // Each crown a slightly different shade, a little redder or greener.
            let tint = vec3<f32>(1.0 + (canopy.tint - 0.5) * 0.3, 1.0 + (canopy.tint - 0.5) * 0.12, 1.0);
            // Where no crown stands the ground shows through, in shade.
            let lit = colour * mix(0.62, 1.05, canopy.height) * tint;
            let lumpy = lit * mix(1.0, 0.7 + 0.6 * lumps, cover.w);
            // From far away, only the average: darker than open ground.
            let wooded = mix(colour * 0.8, lumpy, crown_detail);
            let amount = smoothstep(0.0, 0.25, cover.x);
            colour = mix(colour, wooded, amount);
            bump = mix(bump, canopy.slope * CROWN_BUMP * crown_detail, amount);
        }

        pbr_input.N = normalize(pbr_input.N - vec3<f32>(bump.x, 0.0, bump.y));
    }

    // How far into the cloud this ground stands, 0 below it to 1 inside:
    // only ground below the cloud base is shaded by it.
    let base = sky.sea_level + above.a * BASE_SPAN;
    let into = clamp((place.y - base + FOG_BELOW) / (FOG_BELOW + FOG_ABOVE), 0.0, 1.0);
    let under = 1.0 - smoothstep(0.0, FOG_BELOW / (FOG_BELOW + FOG_ABOVE), into);
    colour *= 1.0 - SHADOW * above.r * sky.shown.y * under;
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    let glow = sky.light.a * (1.0 - smoothstep(GLOW_FULL, GLOW_END, distance(in.world_position.xz, sky.centre)));
    out.color = vec4<f32>(out.color.rgb + colour * glow, out.color.a);
    // Brightness: never darker than this share of the colour in full light.
    out.color = vec4<f32>(max(out.color.rgb, colour * sky.still.x), out.color.a);
    // Ground in the cloud fades into it, by the cover, so peaks rise out of
    // the sheet (with the Clouds setting on).
    let top = CLOUD_DEPTH * above.r;
    let below_top = 1.0 - smoothstep(top - TOP_THINS, top, place.y - base);
    let fog = into * below_top * above.r * MOST_FOG * sky.shown.x;
    out.color = vec4<f32>(mix(out.color.rgb, FOG_COLOUR * sky.light.rgb, fog), out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
