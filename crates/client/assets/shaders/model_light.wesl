// Creatures' models and bags on the ground (`common::ModelMaterial`): Bevy's
// usual lighting, or on Radiance radiance cascades' light where each fragment
// is, taken towards its normal, the sky's light included (radiance cascades
// plan PRs 4 and 5). See docs/context/client/radiance.md.
//
// The reading of radiance follows `sight_mask.wesl` (`radiance_at`,
// `radiance_towards`, `with_ambient`); keep the two alike.

import super::radiance::packing::read;
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct ModelLight {
    // `x` 1 when lit by radiance.
    on: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> model: ModelLight;
// Three texels: (origin, per unit) of radiance's area; the sky's light now
// and 1 when its light is kept in 8 bits; (gain, least light, cascade 0's
// tile).
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var place: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var radiance_light: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var radiance_rays: texture_2d<f32>;

const AMBIENT_LIGHT: f32 = 0.1;
const MOST_RAYS: i32 = 16;
const TAU: f32 = 6.2831853;
// The fixed light giving models their shape (`sight_mask.wesl`'s
// `KEY_LIGHT`): faces turned from it this much darker, faces towards it
// a little lighter.
const KEY_LIGHT: vec3<f32> = vec3<f32>(-0.45, 0.8, -0.4);
const SHAPE_LEAST: f32 = 0.7;
const SHAPE_RANGE: f32 = 0.4;

struct Place {
    origin: vec2<f32>,
    per_unit: vec2<f32>,
    sky: vec3<f32>,
    tile: vec2<i32>,
    gain: f32,
    least: f32,
    packed: bool,
}

fn read_place() -> Place {
    let first = textureLoad(place, vec2<i32>(0, 0), 0);
    let second = textureLoad(place, vec2<i32>(1, 0), 0);
    let third = textureLoad(place, vec2<i32>(2, 0), 0);
    return Place(first.xy, first.zw, second.rgb, vec2<i32>(third.zw), third.x, third.y, second.w > 0.5);
}

// One of the four texels round a place (`low` its corner, in texels),
// clamped to `size`; `corner_weight` its weight.
fn corner_texel(low: vec2<f32>, corner: i32, size: vec2<i32>) -> vec2<i32> {
    let offset = vec2<i32>(corner % 2, corner / 2);
    return clamp(vec2<i32>(low) + offset, vec2<i32>(0), size - vec2<i32>(1));
}

fn corner_weight(t: vec2<f32>, corner: i32) -> f32 {
    let offset = vec2<f32>(f32(corner % 2), f32(corner / 2));
    return mix(1.0 - t.x, t.x, offset.x) * mix(1.0 - t.y, t.y, offset.y);
}

// Radiance's light from every way at a place (drawing-origin world `x`, `z`).
fn radiance_at(p: Place, at: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(radiance_light));
    let spot = (at - p.origin) * p.per_unit * vec2<f32>(size) - 0.5;
    let low = floor(spot);
    var light = vec3<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let texel = corner_texel(low, corner, size);
        let found = read(textureLoad(radiance_light, texel, 0).rgb, p.packed);
        light += found * corner_weight(spot - low, corner);
    }
    return light;
}

// One cascade 0 probe's light coming towards a face looking `facing`.
fn probe_towards(p: Place, probe: vec2<i32>, facing: vec2<f32>) -> vec4<f32> {
    let rays = p.tile.x * p.tile.y;
    var sum = vec4<f32>(0.0);
    for (var ray = 0; ray < MOST_RAYS; ray++) {
        if ray >= rays {
            break;
        }
        let angle = (f32(ray) + 0.5) / f32(rays) * TAU;
        let weight = max(dot(vec2<f32>(cos(angle), sin(angle)), facing), 0.0);
        let texel = probe * p.tile + vec2<i32>(ray % p.tile.x, ray / p.tile.x);
        let found = read(textureLoad(radiance_rays, texel, 0).rgb, p.packed);
        sum += vec4<f32>(found * weight, weight);
    }
    return sum;
}

fn probe_spacing(p: Place) -> f32 {
    let spacing = 1.0 / (p.per_unit * vec2<f32>(textureDimensions(radiance_light)));
    return max(spacing.x, spacing.y);
}

// Radiance's light coming towards a face looking `facing`, read at `at`.
fn radiance_towards(p: Place, at: vec2<f32>, facing: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(radiance_light));
    let spot = (at - p.origin) * p.per_unit * vec2<f32>(size) - 0.5;
    let low = floor(spot);
    var sum = vec4<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let probe = corner_texel(low, corner, size);
        sum += probe_towards(p, probe, facing) * corner_weight(spot - low, corner);
    }
    let light = sum.rgb / max(sum.a, 0.0001) * p.gain;
    return max(light, vec3<f32>(p.least));
}

// Radiance's light on top of the ambient, never past full light unless the
// sky is (`sight_mask.wesl`'s `with_ambient`).
fn with_ambient(p: Place, light: vec3<f32>) -> vec3<f32> {
    let lit = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * light;
    let sky = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * p.sky;
    return min(lit, max(vec3<f32>(1.0), sky));
}

// The light on a model's fragment at `at` facing `normal`: what radiance sends
// from above where it stands, blended towards what comes at its side by how
// upright the face is, shaped by the key light.
fn model_light(at: vec2<f32>, normal: vec3<f32>) -> vec3<f32> {
    let p = read_place();
    var light = radiance_at(p, at);
    let flat = length(normal.xz);
    if flat > 0.01 {
        let facing = normal.xz / flat;
        let front = at + facing * probe_spacing(p);
        light = mix(light, radiance_towards(p, front, facing), flat);
    }
    let shape = SHAPE_LEAST + SHAPE_RANGE * max(dot(normal, normalize(KEY_LIGHT)), 0.0);
    return with_ambient(p, light) * shape;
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
    if model.on.x > 0.5 {
        var normal = normalize(in.world_normal);
        if !is_front {
            normal = -normal;
        }
        let lit = pbr_input.material.base_color.rgb * model_light(in.world_position.xz, normal);
        out.color = vec4<f32>(lit + pbr_input.material.emissive.rgb, pbr_input.material.base_color.a);
    } else {
        out.color = apply_pbr_lighting(pbr_input);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
