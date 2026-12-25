// A World Gate's stone (hall_view/stone.rs): the marble's own colour, with
// fine veins of mithril through it. The veins are worked out from the stone's
// own coordinates (the mesh's first picture coordinates, in cells), so each
// gate's veins stay put as it moves, leans or turns. They are polished metal:
// each is rounded across its width and a little uneven along it, and mirrors
// made-up surroundings of light and dark bands, so its glints run along it as
// the camera moves, and slowly by themselves as the bands drift. The marble
// stays matte, in many whites: bands of paler and greyer stone following the
// veins, under soft clouds. The runes (gold) and their black outlines get no veins.
//
// A gate can be burnt out (`burn.wesl`): the veins go first, leaving black
// cracks, and the marble chars outwards from them. Restored, light runs up its
// veins and leaves them metal again: the only light it ever gives.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import super::burn::burnt;
import super::ease::{along, eased};
import super::value_noise::{fbm, noise};

struct Veined {
    // x, y: how fast the two sets of bands the veins mirror drift, in cycles a
    // second (0: still, for Reduce Motion); the rest unused. A whole vec4, as
    // WebGL 2 wants.
    params: vec4<f32>,
    // How burnt out it is, 0 whole to 1 (`ease.wesl`).
    burn: vec4<f32>,
    // Being restored: x when that began, y how long it takes (0: it isn't),
    // z 1 to light up all over at once, gently, for Reduce Motion.
    restored: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> veined: Veined;

// How the main veins lie: how closely (in cells), how much they wander, and
// half their width (in cells, varying along them).
const VEIN_SCALE: f32 = 3.6;
const WARP: f32 = 1.9;
const VEIN_HALF: f32 = 0.0033;
// The faint dark edge each main vein sits in, as wide again either side.
const EDGE: f32 = 2.4;
const EDGE_DARK: f32 = 0.16;
// The hairlines between them.
const HAIR_SCALE: f32 = 6.0;
const HAIR_HALF: f32 = 0.0011;
const HAIR_STRENGTH: f32 = 0.7;
// The least the fields are taken to slope (a cell), so where one lies almost
// flat a vein doesn't spread into a pool; and the most, for passing over stone
// with no vein near.
const LEAST_SLOPE: f32 = 2.0;
const MOST_SLOPE: f32 = 16.0;
// Seen from so far that a pixel is this wide (in cells), the veins begin to
// melt into, and then are, an even sheen as strong as they are on average.
const MELT_FROM: f32 = 0.02;
const MELT_TO: f32 = 0.06;
const MELTED: f32 = 0.05;
// How far the metal's surface tilts: at a vein's sides, and unevenly along it
// (and how closely).
const ROUND: f32 = 0.55;
const UNEVEN: f32 = 0.45;
const UNEVEN_SCALE: f32 = 7.0;
const MITHRIL: vec3<f32> = vec3<f32>(0.88, 0.92, 1.0);
// The marble's own whites: from a cool pale grey to a warm white (times its
// lit colour), in bands (how many as the veins' field goes from 0 to 1) and
// clouds (how closely).
const COOL: vec3<f32> = vec3<f32>(0.78, 0.82, 0.88);
const WARM: vec3<f32> = vec3<f32>(1.3, 1.28, 1.24);
const BANDS: f32 = 34.0;
const CLOUDS: f32 = 1.6;
// The crack a burnt-out vein leaves (times a vein's width), and the ashen lip
// either side of it.
const CRACK: f32 = 2.6;
const LIP: f32 = 5.0;
const LIP_ASH: vec3<f32> = vec3<f32>(0.36, 0.34, 0.32);
// Restoring: the light's colour, how high it has to climb (in cells), and how
// much of the whole time it climbs for before it fades.
const RESTORING: vec3<f32> = vec3<f32>(0.75, 0.9, 1.0);
const CLIMB: f32 = 1.9;
const CLIMB_SHARE: f32 = 0.6;
const TURN: f32 = 6.2831853;

// The field whose middle value (0.5) traces the main veins.
fn vein_field(p: vec2<f32>) -> f32 {
    let q = p * VEIN_SCALE;
    let warp = vec2<f32>(fbm(q * 0.8), fbm(q * 0.8 + vec2<f32>(5.2, 1.3)));
    return fbm(q + warp * WARP);
}

fn hair_field(p: vec2<f32>) -> f32 {
    return fbm(p * HAIR_SCALE + vec2<f32>(11.0, 4.0));
}

// A vein at a point of the stone.
struct Vein {
    // How much of the pixel it covers, and its dark edge.
    cover: f32,
    edge: f32,
    // The way across it, as long as how far out from its middle the point is
    // (0 there, 1 at its sides; less once it is only a few pixels wide, so its two
    // sides don't sparkle).
    out: vec2<f32>,
    // How far the point is from its middle, in cells, and how wide a pixel is.
    away: f32,
    pixel: f32,
}

// How much of a pixel `pixel` wide, `away` from a line's middle, a line `half`
// wide either side covers. One thinner than a pixel grows fainter, instead of
// breaking up and shimmering.
fn covered(away: f32, half: f32, pixel: f32) -> f32 {
    let from_ = max(away - pixel * 0.5, -half);
    let to = min(away + pixel * 0.5, half);
    return clamp((to - from_) / pixel, 0.0, 1.0);
}

// The vein where a field crosses its middle value: `field` is it less that,
// `slope` how it slopes a cell, `dx` and `dy` how far the stone's coordinates
// move a pixel across and down.
fn vein_at(field: f32, slope: vec2<f32>, half: f32, dx: vec2<f32>, dy: vec2<f32>) -> Vein {
    let steepness = length(slope);
    let across = slope / max(steepness, 0.0001);
    let away = field / max(steepness, LEAST_SLOPE);
    let pixel = max(abs(dot(across, dx)) + abs(dot(across, dy)), 0.00001);
    var vein: Vein;
    vein.away = away;
    vein.pixel = pixel;
    vein.cover = covered(away, half, pixel);
    vein.edge = covered(away, half * EDGE, pixel);
    vein.out = across * clamp(away / half, -1.0, 1.0) * min(0.5 * half / pixel, 1.0);
    return vein;
}

// The made-up surroundings the metal mirrors, looking `way`: broad light and
// dark bands with finer ones over them, brighter above, drifting slowly.
fn surroundings(way: vec3<f32>) -> f32 {
    let drift = fract(globals.time * veined.params.xy);
    let broad = 0.5 + 0.5 * sin(TURN * (dot(way, vec3<f32>(0.5, 0.9, 0.35)) + drift.x));
    let fine = 0.5 + 0.5 * sin(TURN * (dot(way, vec3<f32>(-1.3, 1.1, 1.6)) - drift.y));
    let glint = pow(broad, 3.0) * pow(fine, 3.0);
    return 0.5 + 0.85 * smoothstep(0.15, 0.6, broad) + 0.3 * fine + 0.15 * way.y + 1.6 * glint;
}

// How much of a colour is the white stone: none for the gold runes and their
// black outlines.
fn stone_share(colour: vec3<f32>) -> f32 {
    let most = max(colour.r, max(colour.g, colour.b));
    let least = min(colour.r, min(colour.g, colour.b));
    let greyness = 1.0 - smoothstep(0.3, 0.5, (most - least) / max(most, 0.0001));
    return greyness * smoothstep(0.05, 0.15, most);
}

// The marble's white at a point: `field` is the veins' field there (less its
// middle), `change` how much that changes over a pixel, so bands too fine to
// see even out.
fn marble(p: vec2<f32>, field: f32, change: f32) -> vec3<f32> {
    let wide = noise(vec2<f32>(field * BANDS * 0.35, 4.5));
    let narrow = noise(vec2<f32>(field * BANDS, 9.5));
    let seen = 1.0 - smoothstep(0.3, 1.0, change * BANDS);
    let bands = mix(0.5, smoothstep(0.2, 0.8, wide) * 0.6 + narrow * 0.4, seen);
    let clouds = smoothstep(0.25, 0.75, fbm(p * CLOUDS + vec2<f32>(21.0, 6.0)));
    return mix(COOL, WARM, clamp(bands * 0.6 + clouds * 0.4, 0.0, 1.0));
}

// Being restored, at a height up the stone (in cells).
struct Restoring {
    // How much of the metal is back, and how brightly it shines, 0 to 1.
    back: f32,
    shine: f32,
}

fn restoring(height: f32) -> Restoring {
    var now: Restoring;
    if veined.restored.y <= 0.0 {
        return now;
    }
    let done = along(veined.restored.x, veined.restored.y, globals.time);
    let climbed = min(done / CLIMB_SHARE, 1.0);
    let risen = climbed * (CLIMB + 0.5) - 0.25;
    now.back = mix(
        smoothstep(-0.25, 0.25, risen - height),
        smoothstep(0.0, 1.0, climbed),
        veined.restored.z,
    );
    let fading = 1.0 - smoothstep(CLIMB_SHARE, 1.0, done);
    now.shine = now.back * fading * mix(1.0, 0.45, veined.restored.z);
    return now;
}

// The stone's colour as lit (`lit`), with the mithril veins through it.
// `base` is its own colour, to keep the veins off the runes.
@if(VERTEX_UVS_A)
fn with_veins(in: VertexOutput, base: vec3<f32>, lit: vec3<f32>) -> vec3<f32> {
    let p = in.uv;
    // Everything that looks at the pixels beside this one, before any return.
    let dx = dpdx(p);
    let dy = dpdy(p);
    let world_dx = dpdx(in.world_position.xyz);
    let world_dy = dpdy(in.world_position.xyz);

    let pixel = max(length(dx), length(dy));
    let melt = smoothstep(MELT_FROM, MELT_TO, pixel);
    let field = vein_field(p) - 0.5;
    let hair_value = hair_field(p) - 0.5;
    let stone = stone_share(base);
    let change = fwidth(field);
    var toned = lit * mix(vec3<f32>(1.0), marble(p, field, change), stone);
    // As bright as the stone is lit, so it never glows in the dark.
    let light = dot(lit, vec3<f32>(0.2126, 0.7152, 0.0722));

    // Whole stone (nearly every gate) does none of this.
    let burn = eased(veined.burn, globals.time);
    let changed = burn > 0.0 || veined.restored.y > 0.0;
    var widest = EDGE;
    var share = 0.0;
    var again: Restoring;
    again.back = 1.0;
    if changed && stone > 0.0 {
        widest = LIP;
        again = restoring(p.y);
        let left = burnt(toned, p, abs(field), change, burn, light);
        share = left.share * stone;
        toned = mix(toned, left.colour, stone);
        // A soft light in the marble round the veins as they come back.
        toned += RESTORING * again.shine * 0.3 * exp(-abs(field) * 28.0) * stone;
    }

    let near = MOST_SLOPE * (VEIN_HALF * widest * 1.4 + pixel);
    if stone <= 0.0 || (melt <= 0.0 && min(abs(field), abs(hair_value)) > near) {
        return toned;
    }

    let step = 0.004;
    let right = p + vec2<f32>(step, 0.0);
    let up = p + vec2<f32>(0.0, step);
    let slope = (vec2<f32>(vein_field(right), vein_field(up)) - 0.5 - field) / step;
    let hair_slope = (vec2<f32>(hair_field(right), hair_field(up)) - 0.5 - hair_value) / step;
    let half = VEIN_HALF * (0.6 + 0.8 * noise(p * 4.0 + vec2<f32>(3.0, 8.0)));
    let main_vein = vein_at(field, slope, half, dx, dy);
    let hair = vein_at(hair_value, hair_slope, HAIR_HALF, dx, dy);
    // The hairlines go as the burn reaches them, the main veins with the first
    // of it; both come back only as the gate is restored.
    let hair_cover = hair.cover * HAIR_STRENGTH * (1.0 - share);
    let cover = mix(max(main_vein.cover, hair_cover), MELTED, melt) * stone * again.back;
    var edged = toned * (1.0 - EDGE_DARK * main_vein.edge * (1.0 - melt) * stone);
    if changed {
        let gone = (1.0 - again.back) * (1.0 - melt) * stone;
        let lip = covered(main_vein.away, half * LIP, main_vein.pixel) * share;
        let crack = covered(main_vein.away, half * CRACK, main_vein.pixel);
        let hair_crack = covered(hair.away, HAIR_HALF * CRACK, hair.pixel) * share * 0.8;
        edged = mix(edged, LIP_ASH * light, lip * gone * 0.7);
        edged *= 1.0 - max(crack, hair_crack) * gone * 0.96;
    }

    // The metal's own surface: rounded across the vein, uneven along it.
    let uneven = vec2<f32>(
        noise(p * UNEVEN_SCALE),
        noise(p * UNEVEN_SCALE + vec2<f32>(31.0, 17.0)),
    ) * 2.0 - 1.0;
    let out = select(hair.out, main_vein.out, main_vein.cover >= hair_cover);
    let lean = out * ROUND + uneven * UNEVEN;
    // The same lean over the surface in the world.
    let flat_normal = normalize(in.world_normal);
    let one = cross(world_dy, flat_normal);
    let other = cross(flat_normal, world_dx);
    let turned = sign(dot(world_dx, one)) * (dot(lean, dx) * one + dot(lean, dy) * other);
    let tilt = turned / max(length(turned), 1e-12) * length(lean);
    let normal = normalize(flat_normal - tilt);

    let towards = normalize(view.world_position - in.world_position.xyz);
    let mirrored = surroundings(reflect(-towards, normal));
    let metal = MITHRIL * light * mirrored + RESTORING * again.shine;
    return mix(edged, metal, cover);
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
