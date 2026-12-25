// A dungeon surface: the standard material, shown only on the side of the sight
// mask it belongs to, so the edge of sight falls part way across a cell. See
// docs/context/client/dungeon_map.md.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{globals, view},
    pbr_bindings,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, main_pass_post_lighting_processing},
};
import super::liquid::{Look, liquid_texel};
import super::mask_params::mask;
import super::radiance::packing::read;
import super::sun_shade::shaded;
@if(VIEW_TRANSMISSION_TEXTURE) import super::haze::haze_fragment;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var mask_picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var mask_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var relief_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var relief_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var ground_layers: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var ground_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var ground_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var radiance_light: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var radiance_rays: texture_2d<f32>;

// How far in front of an upright surface the mask is read, in world units (a
// tenth of a cell): a wall's side stands right on the edge of what is in sight.
const IN_FRONT: f32 = 2.4;

// Tops, facing up over the floor: sight stops at the wall below them, so they go
// by the cell, as they always did. Match `RAISED` in mesh.rs. Measured from the
// ground under them, which raised wilderness cells give as `uv_b.x`.
const RAISED: f32 = 1.0;
const RAISED_NORMAL: f32 = 0.5;

// Round the wedge's point, everything is in it (world units, a fifth of a
// cell), so what stands right over the player is hidden whichever way it opens.
const WEDGE_NEAR: f32 = 4.8;


// The fixed light the normal maps are shaded against: from high up, towards
// the camera's usual left (world x west, z north), and how much the relief
// may lighten or darken the light.
const KEY_LIGHT: vec3<f32> = vec3<f32>(-0.45, 0.8, -0.4);
const RELIEF_STRENGTH: f32 = 0.9;
const RELIEF_LEAST: f32 = 0.45;
const RELIEF_MOST: f32 = 1.45;
// How tight a liquid's glints are.
const GLINT_POWER: f32 = 48.0;

// The outside ground: a cell's size in world units (`CELL_SIZE`), how many
// kinds there are (the normal maps follow the colours in `ground_layers`),
// and how far, in cells, the borders between kinds wander.
const CELL: f32 = 24.0;
const GROUND_KINDS: i32 = 16;
const GROUND_WANDER: f32 = 0.35;

// Memory's sepia (`common::sepia`): how far each channel bends from grey, and
// the palest colour it reaches, both on screen (sRGB).
const SEPIA_CURVE: vec3<f32> = vec3<f32>(0.85, 1.0, 1.3);
const SEPIA_PAPER: vec3<f32> = vec3<f32>(1.0, 0.95, 0.84);
const GAMMA: f32 = 2.2;

// Picture coordinates from where a surface is, so neighbouring cells join
// without seams: floors (and anything facing up) from above, `u` east and
// `v` south; walls and other upright faces from the side they face, `v` down.
fn world_uv(at: vec3<f32>, normal: vec3<f32>) -> vec2<f32> {
    let size = abs(normal);
    if size.y >= max(size.x, size.z) {
        return at.xz;
    }
    if size.x >= size.z {
        return vec2<f32>(at.z, -at.y);
    }
    return vec2<f32>(at.x, -at.y);
}

// Which way the picture's right (`u`) and down (`v`) run on a surface, from
// how its picture coordinates change across the screen.
fn picture_axes(normal: vec3<f32>, at: vec3<f32>, uv: vec2<f32>) -> mat2x3<f32> {
    let across = dpdx(at);
    let down = dpdy(at);
    let uv_across = dpdx(uv);
    let uv_down = dpdy(uv);
    let down_perp = cross(down, normal);
    let across_perp = cross(normal, across);
    let u = down_perp * uv_across.x + across_perp * uv_down.x;
    let v = down_perp * uv_across.y + across_perp * uv_down.y;
    let scale = inverseSqrt(max(max(dot(u, u), dot(v, v)), 1.0e-12));
    return mat2x3<f32>(u * scale, v * scale);
}

// How much brighter or darker the normal map makes a texel than its flat
// surface, under `KEY_LIGHT`.
fn relief_shade(normal: vec3<f32>, at: vec3<f32>, uv: vec2<f32>) -> f32 {
    let bump = textureSample(relief_map, relief_sampler, uv).xyz * 2.0 - 1.0;
    return relief_of(normal, at, uv, bump);
}

// How much a normal map bends a surface's normal, for a texel `bump` of it.
fn relief_of(normal: vec3<f32>, at: vec3<f32>, uv: vec2<f32>, bump: vec3<f32>) -> f32 {
    let axes = picture_axes(normal, at, uv);
    // OpenGL normal maps: green points up the picture, against `v`.
    let bent = normalize(axes[0] * bump.x - axes[1] * bump.y + normal * bump.z);
    let key = normalize(KEY_LIGHT);
    let change = dot(bent, key) - dot(normal, key);
    return clamp(1.0 + change * RELIEF_STRENGTH, RELIEF_LEAST, RELIEF_MOST);
}

// A smooth bump between 0 and 1 over the world, for the ground's borders.
fn wander(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let t = at - cell;
    let s = t * t * (3.0 - 2.0 * t);
    let a = hash(cell);
    let b = hash(cell + vec2<f32>(1.0, 0.0));
    let c = hash(cell + vec2<f32>(0.0, 1.0));
    let d = hash(cell + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// A number from 0 to 1 for a whole-numbered place (Dave Hoskins' hash
// without sine, which keeps its precision far from the origin).
fn hash(at: vec2<f32>) -> f32 {
    var p = fract(vec3<f32>(at.x, at.y, at.x) * 0.1031);
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

// The ground kind (its layer) of a cell, clamped to the map.
fn ground_kind(cell: vec2<i32>) -> i32 {
    let size = vec2<i32>(mask.ground_size);
    let at = clamp(cell - vec2<i32>(mask.ground_origin), vec2<i32>(0), size - vec2<i32>(1));
    return i32(round(textureLoad(ground_map, at, 0).r * 255.0));
}

fn ground_repeat(kind: i32) -> f32 {
    return mask.ground_repeat[kind / 4][kind % 4];
}

// The outside ground at a place: the kinds of the four cells round it, blended
// by how near their middles are (the borders wandering), with their normal
// maps' bump. `uv` is in world units; `plain` the last mip level only.
struct Ground {
    colour: vec3<f32>,
    bump: vec3<f32>,
}

// Shifts of a repeated picture by whole steps of a slow noise, so its repeats
// don't line up (Inigo Quilez's texture repetition): how many repeats the
// noise takes to change, and how many shifts it goes through.
const SHIFT_REPEATS: f32 = 5.0;
const SHIFTS: f32 = 8.0;

// The shift of a step of the noise, in repeats.
fn picture_shift(whole: f32) -> vec2<f32> {
    return vec2<f32>(hash(vec2<f32>(whole, 7.0)), hash(vec2<f32>(whole, 19.0)));
}

// One kind's texture at a place, its repeats hidden unless it lines up.
fn kind_at(kind: i32, uv: vec2<f32>, across: vec2<f32>, down: vec2<f32>) -> Ground {
    let repeat = ground_repeat(kind);
    let scale = 1.0 / max(abs(repeat), 1.0);
    let here = uv * scale;
    let dx = across * scale;
    let dy = down * scale;
    if repeat < 0.0 {
        return layer_at(kind, here, dx, dy);
    }
    let steps = wander(here / SHIFT_REPEATS) * SHIFTS;
    let whole = floor(steps);
    // Mostly one shift or the other: blending blurs.
    let share = smoothstep(0.3, 0.7, steps - whole);
    if share <= 0.0 {
        return layer_at(kind, here + picture_shift(whole), dx, dy);
    }
    if share >= 1.0 {
        return layer_at(kind, here + picture_shift(whole + 1.0), dx, dy);
    }
    let one = layer_at(kind, here + picture_shift(whole), dx, dy);
    let other = layer_at(kind, here + picture_shift(whole + 1.0), dx, dy);
    return Ground(mix(one.colour, other.colour, share), mix(one.bump, other.bump, share));
}

// A layer's colour and bump. `dx` and `dy` are how `at` changes across the
// screen, given as this is called from branches.
fn layer_at(kind: i32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Ground {
    let colour = textureSampleGrad(ground_layers, ground_sampler, at, kind, dx, dy);
    let relief = textureSampleGrad(
        ground_layers, ground_sampler, at, kind + GROUND_KINDS, dx, dy,
    );
    // Stored as plain numbers in an sRGB array: undone.
    let bump = pow(relief.rgb, vec3<f32>(1.0 / GAMMA)) * 2.0 - 1.0;
    return Ground(colour.rgb, bump);
}

fn ground_at(at: vec3<f32>, uv: vec2<f32>, plain: bool) -> Ground {
    let across = dpdx(uv);
    let down = dpdy(uv);
    let place = at.xz / CELL;
    let bend = vec2<f32>(wander(place * 1.7), wander(place * 1.7 + vec2<f32>(31.0, 17.0)));
    let moved = place + (bend - 0.5) * 2.0 * GROUND_WANDER;
    let first = floor(moved);
    let t = moved - first;
    let s = t * t * (3.0 - 2.0 * t);
    var kinds: array<i32, 4>;
    var weights: array<f32, 4>;
    for (var corner = 0; corner < 4; corner++) {
        let offset = vec2<i32>(corner % 2, corner / 2);
        let weight = mix(1.0 - s.x, s.x, f32(offset.x)) * mix(1.0 - s.y, s.y, f32(offset.y));
        let kind = ground_kind(vec2<i32>(first) + offset);
        // Each kind is read once, however many of the cells are it: with the
        // first of them.
        var slot = corner;
        for (var before = corner - 1; before >= 0; before--) {
            if kinds[before] == kind {
                slot = before;
            }
        }
        kinds[corner] = kind;
        weights[corner] = 0.0;
        weights[slot] += weight;
    }
    let last = max(mask.levels.y - 1.0, 0.0);
    var ground = Ground(vec3<f32>(0.0), vec3<f32>(0.0));
    for (var corner = 0; corner < 4; corner++) {
        if weights[corner] <= 0.0 {
            continue;
        }
        if plain {
            let middle = vec2<f32>(0.5);
            let colour = textureSampleLevel(
                ground_layers, ground_sampler, middle, kinds[corner], last,
            );
            ground.colour += colour.rgb * weights[corner];
            ground.bump += vec3<f32>(0.0, 0.0, 1.0) * weights[corner];
        } else {
            let found = kind_at(kinds[corner], uv, across, down);
            ground.colour += found.colour * weights[corner];
            ground.bump += found.bump * weights[corner];
        }
    }
    return ground;
}

// Radiance cascades' light at a place on the floor (drawing-origin world `x`
// and `z`), filtered between its probes; alpha is how far it is under the sky.
fn radiance_at(at: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(radiance_light));
    let place = (at - mask.radiance_place.xy) * mask.radiance_place.zw * size - 0.5;
    let low = floor(place);
    let t = place - low;
    let most = vec2<i32>(size) - vec2<i32>(1);
    var light = vec4<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let offset = vec2<i32>(corner % 2, corner / 2);
        let texel = clamp(vec2<i32>(low) + offset, vec2<i32>(0), most);
        let weight = mix(1.0 - t.x, t.x, f32(offset.x)) * mix(1.0 - t.y, t.y, f32(offset.y));
        let found = textureLoad(radiance_light, texel, 0);
        light += vec4<f32>(read(found.rgb, mask.sky.w > 0.5), found.a) * weight;
    }
    return light;
}

// The dull light everywhere, as `dungeon_map`'s `AMBIENT_LIGHT`.
const AMBIENT_LIGHT: f32 = 0.1;

// Radiance's light (sky and lamps) on top of the ambient, as the cell light
// has it (`with_ambient`): never past full light unless the sky is.
fn with_ambient(light: vec3<f32>) -> vec3<f32> {
    let lit = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * light;
    let sky = AMBIENT_LIGHT + (1.0 - AMBIENT_LIGHT) * mask.sky.rgb;
    return min(lit, max(vec3<f32>(1.0), sky));
}

// The most rays cascade 0 may have (`gather.wesl`'s `MOST_RAYS`).
const MOST_RAYS: i32 = 16;
const TAU: f32 = 6.2831853;
// Faces with a normal this flat stand upright (`Takes::takes`).
const UPRIGHT: f32 = 0.5;

// One cascade 0 probe's light coming towards a face looking `facing` (world
// `x` and `z`, of length 1): its directions in front of the face, each by
// how squarely it meets it (`cascade.wesl` sends ray `i` at angle
// `(i + 0.5) / rays` of a turn, finding the light coming back along it).
fn probe_towards(probe: vec2<i32>, facing: vec2<f32>) -> vec4<f32> {
    let tile = vec2<i32>(mask.rays_read.xy);
    let rays = tile.x * tile.y;
    var sum = vec4<f32>(0.0);
    for (var ray = 0; ray < MOST_RAYS; ray++) {
        if ray >= rays {
            break;
        }
        let angle = (f32(ray) + 0.5) / f32(rays) * TAU;
        let weight = max(dot(vec2<f32>(cos(angle), sin(angle)), facing), 0.0);
        let texel = probe * tile + vec2<i32>(ray % tile.x, ray / tile.x);
        let ray_light = read(textureLoad(radiance_rays, texel, 0).rgb, mask.sky.w > 0.5);
        sum += vec4<f32>(ray_light * weight, weight);
    }
    return sum;
}

// The space between cascade 0's probes in world units, the larger way.
fn probe_spacing() -> f32 {
    let spacing = 1.0 / (mask.radiance_place.zw * vec2<f32>(textureDimensions(radiance_light)));
    return max(spacing.x, spacing.y);
}

// Radiance's light coming towards a face looking `facing`, read at `at`
// (drawing-origin world `x` and `z`; a probe's spacing in front of the face,
// so the probes it blends lie outside the wall), between the four nearest
// probes, with the gather's gain and least light; alpha as `radiance_at`'s.
fn radiance_towards(at: vec2<f32>, facing: vec2<f32>) -> vec4<f32> {
    let probes = vec2<f32>(textureDimensions(radiance_light));
    let place = (at - mask.radiance_place.xy) * mask.radiance_place.zw * probes - 0.5;
    let low = floor(place);
    let t = place - low;
    let most = vec2<i32>(probes) - vec2<i32>(1);
    var sum = vec4<f32>(0.0);
    var under_sky = 0.0;
    for (var corner = 0; corner < 4; corner++) {
        let offset = vec2<i32>(corner % 2, corner / 2);
        let probe = clamp(vec2<i32>(low) + offset, vec2<i32>(0), most);
        let weight = mix(1.0 - t.x, t.x, f32(offset.x)) * mix(1.0 - t.y, t.y, f32(offset.y));
        sum += probe_towards(probe, facing) * weight;
        let first_ray = probe * vec2<i32>(mask.rays_read.xy);
        under_sky += textureLoad(radiance_rays, first_ray, 0).a * weight;
    }
    let light = sum.rgb / max(sum.a, 0.0001) * mask.rays_read.z;
    return vec4<f32>(max(light, vec3<f32>(mask.rays_read.w)), under_sky);
}

// The brightest of radiance's light either side of a place, two probes'
// spacing away each way: for the tops of walls, inside which there is no
// light to read.
fn radiance_beside(at: vec2<f32>) -> vec4<f32> {
    let away = probe_spacing() * 2.0;
    var light = vec4<f32>(0.0);
    for (var side = 0; side < 4; side++) {
        var offset = vec2<f32>(away, 0.0);
        if side % 2 == 1 {
            offset = -offset;
        }
        if side >= 2 {
            offset = offset.yx;
        }
        light = max(light, radiance_at(at + offset));
    }
    return light;
}

// `light` with `shade` of the sun's or moon's part of the sky's light taken
// away, as far as it is under the sky (alpha); lamps' light stays.
fn without_sun(light: vec4<f32>, shade: f32) -> vec3<f32> {
    return max(light.rgb - mask.sun_shade.rgb * light.a * shade, vec3<f32>(0.0));
}

// A face's light (`mask.radiance`), from its vertex colour, which holds only
// its own tint and shading: radiance brings all the light. Upright faces take
// what radiance sends towards them a probe's spacing in front of them, faces
// up what it has where they are; the tops of walls (2) the brightest beside
// them, roofs (3) the sky's light alone. The sky's light is in radiance's,
// and `shade` (0 to 1) of the sun's part of it is taken away under the sky.
fn lit_by_radiance(tint: vec3<f32>, at: vec2<f32>, normal: vec3<f32>, shade: f32) -> vec3<f32> {
    if mask.radiance > 2.5 {
        return tint * with_ambient(without_sun(vec4<f32>(mask.sky.rgb, 1.0), shade));
    }
    // Radiance's light has the gather's gain, the sky's in it too.
    let gained = shade * mask.rays_read.z;
    let flat = normal.xz;
    let upright = abs(normal.y) < UPRIGHT && dot(flat, flat) > 0.0001;
    if !upright {
        if mask.radiance > 1.5 {
            return tint * with_ambient(without_sun(radiance_beside(at), gained));
        }
        return tint * with_ambient(without_sun(radiance_at(at), gained));
    }
    let facing = normalize(flat);
    let front = at + facing * probe_spacing();
    return tint * with_ambient(without_sun(radiance_towards(front, facing), gained));
}

// A colour in linear light as memory's sepia, its lightness kept.
fn sepia(colour: vec3<f32>) -> vec3<f32> {
    let on_screen = pow(max(colour, vec3<f32>(0.0)), vec3<f32>(1.0 / GAMMA));
    let lightness = clamp(dot(on_screen, vec3<f32>(0.299, 0.587, 0.114)), 0.0, 1.0);
    let toned = pow(vec3<f32>(lightness), SEPIA_CURVE) * SEPIA_PAPER;
    return pow(toned, vec3<f32>(GAMMA));
}

// A liquid's surface (`mask.liquid`), drawn from its look: lit by `in`'s
// colour (radiance's light on it) and the key light, with its glow shining whatever the light, in
// sepia when remembered. Its picture coordinates are how it flows there
// (mesh/flow.rs).
fn liquid_fragment(in: VertexOutput, is_front: bool, normal: vec3<f32>) -> FragmentOutput {
    var seconds = 0.0;
    if mask.flowing > 0.5 {
        seconds = globals.time;
    }
    let look = Look(mask.liquid[0], mask.liquid[1], mask.liquid[2]);
    var up = normal;
    if !is_front {
        up = -normal;
    }
    let at = (in.world_position.xz + mask.world_shift) / CELL;
    let texel = liquid_texel(at, in.uv, seconds, look, up, mask.plain > 0.5);
    var light = vec4<f32>(1.0);
    @if(VERTEX_COLORS) {
        light = in.color;
    }
    let key = normalize(KEY_LIGHT);
    let change = dot(texel.normal, key) - dot(up, key);
    let shade = clamp(1.0 + change * RELIEF_STRENGTH, RELIEF_LEAST, RELIEF_MOST);
    var lit = texel.colour * light.rgb * shade;
    if texel.glint > 0.0 {
        let to_eye = normalize(view.world_position - in.world_position.xyz);
        let half_way = normalize(key + to_eye);
        let shine = pow(max(dot(texel.normal, half_way), 0.0), GLINT_POWER);
        lit += vec3<f32>(shine * texel.glint) * light.rgb;
    }
    var colour = mix(lit, texel.colour, texel.glow);
    if mask.sepia > 0.5 {
        colour = sepia(texel.colour) * light.rgb;
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let base = pbr_bindings::material.base_color;
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        vec4<f32>(colour * base.rgb, base.a * light.a),
    );
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, pbr_input.material.base_color);
    return out;
}

// Heat haze over lava in sight: cut by the mask read just inside the lava
// (the sheet's sides face out of it), never by the wedge (only the player's
// floor has lava drawn under haze).
@if(VIEW_TRANSMISSION_TEXTURE)
fn haze_masked(in: VertexOutput, normal: vec3<f32>) -> FragmentOutput {
    let at = in.world_position.xz - normal.xz * IN_FRONT;
    let place = (at - mask.origin) * mask.per_unit;
    if textureSampleLevel(mask_picture, mask_sampler, place, 0.0).r <= 0.5 {
        discard;
    }
    return haze_fragment(in, mask.world_shift, mask.haze);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VIEW_TRANSMISSION_TEXTURE) {
        if mask.haze > 0.0 {
            return haze_masked(in, normalize(in.world_normal));
        }
    }
    // Sampled before anything can return, as derivatives need every fragment.
    let normal = normalize(in.world_normal);
    var shade = 0.0;
    if mask.sun_shade.r + mask.sun_shade.g + mask.sun_shade.b > 0.0 {
        var place = in.world_position;
        @if(VERTEX_UVS_B) {
            // A wall's top as where it would be at full height: one cut down
            // near the player is inside what throws the wall's shadow.
            let up = place.y - in.uv_b.x > RAISED && normal.y > RAISED_NORMAL;
            if up && mask.radiance > 1.5 && mask.radiance < 2.5 {
                place.y = max(place.y, in.uv_b.x + CELL);
            }
        }
        shade = shaded(place, normal, in.position.xy, 0.0);
    }
    let at = in.world_position.xz + normal.xz * IN_FRONT;
    let place = (at - mask.origin) * mask.per_unit;
    let in_sight = textureSample(mask_picture, mask_sampler, place).r > 0.5;
    var ground = 0.0;
    @if(VERTEX_UVS_B) {
        ground = in.uv_b.x;
    }
    let raised = in.world_position.y - ground > RAISED && normal.y > RAISED_NORMAL;
    if !raised && ((mask.side > 0.0 && !in_sight) || (mask.side < 0.0 && in_sight)) {
        discard;
    }
    if mask.wedge_on > 0.5 {
        let offset = in.world_position.xz - mask.wedge_at;
        let along = dot(offset, mask.wedge_towards);
        if along >= mask.wedge_cos * length(offset) - WEDGE_NEAR {
            discard;
        }
    }

    var input = in;
    @if(VERTEX_COLORS) {
        if mask.radiance > 0.5 {
            let lit = lit_by_radiance(in.color.rgb, in.world_position.xz, normal, shade);
            input.color = vec4<f32>(lit, in.color.a);
        }
    }
    if mask.liquid[0].x > 0.5 {
        return liquid_fragment(input, is_front, normal);
    }

    // On the level's own count, not the drawing origin's.
    let world = in.world_position.xyz + vec3<f32>(mask.world_shift.x, 0.0, mask.world_shift.y);
    if mask.repeat > 0.0 {
        input.uv = world_uv(world, normal) / mask.repeat;
    }
    var pbr_input = pbr_input_from_standard_material(input, is_front);
    if mask.ground_size.x > 0.0 && mask.ground_repeat[0].x > 0.0 {
        let plain = mask.plain > 0.5;
        let uv = world_uv(world, normal);
        let ground = ground_at(world, uv, plain);
        var texel = ground.colour;
        if mask.sepia > 0.5 {
            texel = sepia(texel);
        }
        var colour = pbr_bindings::material.base_color * vec4<f32>(texel, 1.0);
        @if(VERTEX_COLORS) {
            colour *= input.color;
        }
        if !plain {
            var facing = normal;
            if !is_front {
                facing = -normal;
            }
            let shade = relief_of(facing, in.world_position.xyz, uv, ground.bump);
            colour = vec4<f32>(colour.rgb * shade, colour.a);
        }
        pbr_input.material.base_color = alpha_discard(
            pbr_input.material.flags,
            pbr_input.material.alpha_cutoff,
            colour,
        );
        var out: FragmentOutput;
        out.color = main_pass_post_lighting_processing(pbr_input, pbr_input.material.base_color);
        return out;
    }
    // Sepia and plain colours are worked out from the picture itself, before
    // the material's and the vertices' colours (radiance's light) multiply it.
    let levels = mask.levels.x;
    let plain = mask.plain > 0.5 && levels > 1.5;
    if mask.sepia > 0.5 || plain {
        var texel = textureSample(
            pbr_bindings::base_color_texture,
            pbr_bindings::base_color_sampler,
            input.uv,
        );
        if plain {
            texel = textureSampleLevel(
                pbr_bindings::base_color_texture,
                pbr_bindings::base_color_sampler,
                input.uv,
                levels - 1.0,
            );
        }
        if mask.sepia > 0.5 {
            texel = vec4<f32>(sepia(texel.rgb), texel.a);
        }
        var colour = pbr_bindings::material.base_color * texel;
        @if(VERTEX_COLORS) {
            colour *= input.color;
        }
        pbr_input.material.base_color = colour;
    }
    if mask.relief > 0.5 && !plain {
        var facing = normal;
        if !is_front {
            facing = -normal;
        }
        let shade = relief_shade(facing, in.world_position.xyz, input.uv);
        pbr_input.material.base_color = vec4<f32>(
            pbr_input.material.base_color.rgb * shade,
            pbr_input.material.base_color.a,
        );
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    var out: FragmentOutput;
    // Unlit: radiance (or the Hall's even light) is in the colour, so real lights would
    // only add a shine.
    out.color = pbr_input.material.base_color;
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
