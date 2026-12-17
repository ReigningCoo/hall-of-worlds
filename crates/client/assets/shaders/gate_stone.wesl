// A World Gate's stone (hall_view/stone.rs): the marble's own colour, with
// thin veins of mithril through it. The veins are worked out from the stone's
// own coordinates (the mesh's first picture coordinates, in cells across and
// up the frame), so each gate's veins stay put as it moves, leans or turns.
// They are solid, but a brightness flows along them by Bevy's clock, as if
// liquid, and they catch the light as metal while the marble stays matte.
// The runes (gold) and their black outlines get no veins.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

struct Veined {
    // x: how fast the brightness flows along the veins, in cycles a second
    // (0: still, for Reduce Motion); the rest unused. A whole vec4, as WebGL 2
    // wants.
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> veined: Veined;

// How the veins lie: their scale (in cells), how much they wander, and how
// thin they are (in noise units, either side of the middle).
const VEIN_SCALE: f32 = 1.5;
const WARP: f32 = 1.9;
const VEIN_WIDTH: f32 = 0.013;
// The faint dark edge each main vein sits in, as wide again either side.
const EDGE: f32 = 2.4;
const EDGE_DARK: f32 = 0.28;
const HAIR_SCALE: f32 = 2.6;
const HAIR_WIDTH: f32 = 0.006;
const HAIR_STRENGTH: f32 = 0.4;
// The flowing brightness: its grain, and how far it slides in one cycle.
const FLOW_SCALE: f32 = 9.0;
const FLOW_REACH: f32 = 0.9;
// The mithril's tint, and where the light comes from (as the gates' baked
// light, `hall_view/gate.rs`).
const MITHRIL: vec3<f32> = vec3<f32>(0.88, 0.91, 0.97);
const LIGHT: vec3<f32> = vec3<f32>(-0.45, 0.8, 0.4);

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(127.1, 311.7));
    let r = q + dot(q, q.yx + 19.19);
    return fract((r.x + r.y) * r.x);
}

// Smooth value noise, 0 to 1.
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amplitude = 0.5;
    var q = p;
    for (var i = 0; i < 4; i++) {
        sum += amplitude * noise(q);
        q = q * 2.03 + vec2<f32>(3.1, 1.7);
        amplitude *= 0.5;
    }
    return sum / 0.9375;
}

// The field whose middle value (0.5) traces the main veins.
fn vein_field(p: vec2<f32>) -> f32 {
    let q = p * VEIN_SCALE;
    let warp = vec2<f32>(fbm(q * 0.8), fbm(q * 0.8 + vec2<f32>(5.2, 1.3)));
    return fbm(q + warp * WARP);
}

// A thin line where `field` crosses the middle, smoothed over a pixel.
fn line(field: f32, width: f32) -> f32 {
    let away = abs(field - 0.5);
    let pixel = fwidth(field);
    return 1.0 - smoothstep(width, width + pixel * 1.5, away);
}

// The brightness flowing along the veins (direction `along`), as a flow map:
// two copies sliding half a cycle apart, each faded out as it wraps round.
fn flowing(p: vec2<f32>, along: vec2<f32>) -> f32 {
    let phase = globals.time * veined.params.x;
    let first = fract(phase);
    let second = fract(phase + 0.5);
    let q = p * FLOW_SCALE;
    let a = noise(q - along * first * FLOW_REACH * FLOW_SCALE);
    let b = noise(q - along * second * FLOW_REACH * FLOW_SCALE + vec2<f32>(17.0, 9.0));
    return mix(a, b, abs(1.0 - 2.0 * first));
}

// How much of a colour is the white stone: none for the gold runes and their
// black outlines.
fn stone_share(colour: vec3<f32>) -> f32 {
    let most = max(colour.r, max(colour.g, colour.b));
    let least = min(colour.r, min(colour.g, colour.b));
    let greyness = 1.0 - smoothstep(0.3, 0.5, (most - least) / max(most, 0.0001));
    return greyness * smoothstep(0.05, 0.15, most);
}

// The stone's colour as lit (`lit`), with the mithril veins through it.
// `base` is its own colour, to keep the veins off the runes.
@if(VERTEX_UVS_A)
fn with_veins(in: VertexOutput, base: vec3<f32>, lit: vec3<f32>) -> vec3<f32> {
    let p = in.uv;
    let field = vein_field(p);
    let hair = fbm(p * HAIR_SCALE + vec2<f32>(11.0, 4.0));
    let vein = max(line(field, VEIN_WIDTH), line(hair, HAIR_WIDTH) * HAIR_STRENGTH);
    let stone = stone_share(base);
    let share = vein * stone;
    let edged = lit * (1.0 - EDGE_DARK * line(field, VEIN_WIDTH * EDGE) * stone);
    if share <= 0.0 {
        return edged;
    }
    // Along the vein: across the field's slope.
    let step = 0.01;
    let slope = vec2<f32>(
        vein_field(p + vec2<f32>(step, 0.0)) - field,
        vein_field(p + vec2<f32>(0.0, step)) - field,
    );
    let along = normalize(vec2<f32>(-slope.y, slope.x) + vec2<f32>(0.0001, 0.0));
    let flow = flowing(p, along);

    let normal = normalize(in.world_normal);
    let towards = normalize(view.world_position - in.world_position.xyz);
    let half_way = normalize(normalize(LIGHT) + towards);
    let gleam = pow(max(dot(normal, half_way), 0.0), 16.0);
    let rim = pow(1.0 - max(dot(normal, towards), 0.0), 3.0);

    // As bright as the stone is lit, so it never glows in the dark.
    let light = dot(lit, vec3<f32>(0.2126, 0.7152, 0.0722));
    let body = MITHRIL * light * (0.95 + 0.6 * flow);
    let shine = vec3<f32>(1.0) * light * (gleam * 2.0 + rim * 0.8) * (0.4 + flow);
    return mix(edged, body + shine, share);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    var out: FragmentOutput;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        // The Hall's gates: light baked into the colours.
        out.color = pbr_input.material.base_color;
    }

    @if(VERTEX_UVS_A) {
        out.color = vec4<f32>(
            with_veins(in, pbr_input.material.base_color.rgb, out.color.rgb),
            out.color.a,
        );
    }

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
