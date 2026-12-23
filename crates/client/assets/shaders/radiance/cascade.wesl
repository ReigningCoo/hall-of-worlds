// One cascade of radiance cascades (`radiance/cascades.rs`). Each pixel of
// the atlas is one probe (a tile of pixels) and one direction in it. It
// marches its own interval through the distance field and finds the light
// there (RGB) and how much got through (β, alpha), then adds the cascade
// above's light from the end of it: L[a,c] = L[a,b] + β·L[b,c], the four
// nearest probes above interpolated and their directions within this one
// averaged. Places are world units (`x` and `z` of the floor).
//
// The sky (radiance cascades plan PR 5): the scene marks cells under the sky
// with alpha `SKY` (`radiance/areas.rs`). An interval starting under a roof
// takes the sky's light where it first meets one, as from a light, so
// daylight comes in through doorways, windows and skylights; one starting
// under the sky passes over them, so it still finds lamps. Cascade 0's
// probes under the sky have the sky's light themselves, from every way, and
// alpha 1 (0 under a roof) to say so.
//
// Things standing in the way (`radiance/blockers.rs`) block as walls do, but
// a probe inside one starts each ray where it leaves it (`edge_of`): else a
// barrel's top and the ground at a trunk's foot would go dark.
//
// Fog (fog plan PR 6, `fog.wesl`): each interval keeps only the share of
// what it found, and of what lies beyond, that gets through the fog it
// crosses, and adds the light the fog scatters back; moving lights' direct
// light dims along its line too.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::packing::{read, store};
import super::things::{has_sky, is_thing};
import super::direct::{Direct, MOST_DIRECT, ray_share};
import super::passers::{Passers, past_passers};
import super::fog::{Fog, fog_share, through_fog};

struct Cascade {
    area_min: vec2<f32>,
    area_size: vec2<f32>,
    probes: vec2<f32>,
    tile: vec2<f32>,
    next_probes: vec2<f32>,
    next_tile: vec2<f32>,
    // Where the interval starts and ends, in world units.
    interval: vec2<f32>,
    scene_size: vec2<f32>,
    branching: f32,
    // 1 for the top cascade: nothing above to merge.
    top: f32,
    steps: f32,
    // 1 for cascade 0, whose probes under the sky have its light.
    first: f32,
    // The sky's light on open ground (`rgb`); `w` flags: 1 rays skip by the
    // distance field, else march evenly; 2 light kept in 8 bits
    // (`packing.wesl`); 4 the bilinear fix. 96 bytes in all.
    sky: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: Cascade;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var scene: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var distance_field: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var above: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> direct: Direct;
// The scene before bounces: walls black, lights glowing (`direct.wesl`).
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var raw: texture_2d<f32>;
// Fog: how to cross it, its field (a texel a cell) and last frame's light.
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var<uniform> fog_params: Fog;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var fog_field: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var fog_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var last_light: texture_2d<f32>;
// Creatures in the way of the moving lights (`passers.wesl`).
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var<uniform> passers: Passers;

const TAU: f32 = 6.2831853;
// The most steps any ray takes (`params.steps` may ask for fewer).
const MOST_STEPS: i32 = 64;
// The most rays above for each ray here (`branching`).
const MOST_BRANCHING: i32 = 4;
// The most scene pixels a probe looks for the edge of a thing it is inside.
const MOST_INSIDE: i32 = 24;
// A scene pixel's alpha: under the sky over this, blocking over `BLOCKS`.
const SKY: f32 = 0.1;
const BLOCKS: f32 = 0.5;

// Whether rays skip open floor by the distance field (`sky.w`'s 1).
fn by_field() -> bool {
    return (i32(params.sky.w + 0.5) & 1) != 0;
}

// Whether light is kept in 8 bits (`sky.w`'s 2).
fn packed() -> bool {
    return (i32(params.sky.w + 0.5) & 2) != 0;
}

// Whether the bilinear fix is on (`sky.w`'s 4).
fn fixed_bilinearly() -> bool {
    return (i32(params.sky.w + 0.5) & 4) != 0;
}

// The scene pixel at a place, or none (alpha 0) outside the area.
fn scene_at(place: vec2<f32>) -> vec4<f32> {
    let texel = params.area_size / params.scene_size;
    let pixel = (place - params.area_min) / texel;
    if any(pixel < vec2<f32>(0.0)) || any(pixel >= params.scene_size) {
        return vec4<f32>(0.0);
    }
    return textureLoad(scene, vec2<i32>(pixel), 0);
}

// Whether a place is open floor under a roof.
fn roofed(place: vec2<f32>) -> bool {
    return scene_at(place).a <= SKY;
}

// Whether a probe is under the sky: its pixel, or if it lies in a wall, a
// pixel either side of it.
fn sky_over(place: vec2<f32>) -> bool {
    let found = scene_at(place).a;
    if found <= BLOCKS || is_thing(found) {
        return has_sky(found);
    }
    let texel = params.area_size / params.scene_size;
    for (var side = 0; side < 4; side++) {
        let way = vec2<f32>(vec2<i32>(side % 2, side / 2) * 2 - vec2<i32>(1));
        var offset = vec2<f32>(way.x, 0.0);
        if side >= 2 {
            offset = vec2<f32>(0.0, way.y);
        }
        if has_sky(scene_at(place + offset * texel * 2.0).a) {
            return true;
        }
    }
    return false;
}

// How far along `way` from `at` a probe inside a thing is out of it, at most
// `most`: 0 for one that isn't inside any.
fn edge_of(at: vec2<f32>, way: vec2<f32>, most: f32) -> f32 {
    let texel = params.area_size / params.scene_size;
    let step = min(texel.x, texel.y);
    var t = 0.0;
    for (var i = 0; i < MOST_INSIDE; i++) {
        if t >= most || !is_thing(scene_at(at + way * t).a) {
            break;
        }
        t += step;
    }
    return min(t, most);
}

// The light along `way` from `start` between `a` and `b`, and how much of
// what lies beyond gets through (alpha): 0 on meeting a wall or a light, or
// leaving the area. `stopped` is set to where it stopped.
fn march(start: vec2<f32>, way: vec2<f32>, a: f32, b: f32, stopped: ptr<function, f32>) -> vec4<f32> {
    let texel = params.area_size / params.scene_size;
    let least_step = min(texel.x, texel.y) * 0.5;
    // Without the field, even steps over the interval.
    let even_step = max((b - a) / max(params.steps, 1.0), least_step);
    let reach = length(texel) * 0.5;
    let indoors = roofed(start + way * a);
    var t = a;
    *stopped = b;
    for (var i = 0; i < MOST_STEPS; i++) {
        if f32(i) >= params.steps || t > b {
            break;
        }
        let pixel = (start + way * t - params.area_min) / texel;
        if any(pixel < vec2<f32>(0.0)) || any(pixel >= params.scene_size) {
            *stopped = t;
            return vec4<f32>(0.0);
        }
        let at = vec2<i32>(pixel);
        let found = textureLoad(scene, at, 0);
        if found.a > BLOCKS {
            *stopped = t;
            return vec4<f32>(read(found.rgb, packed()), 0.0);
        }
        if indoors && found.a > SKY {
            *stopped = t;
            return vec4<f32>(params.sky.rgb, 0.0);
        }
        if !by_field() {
            t += even_step;
            continue;
        }
        let nearest = textureLoad(distance_field, at, 0);
        if nearest.z < 0.5 {
            // Nothing anywhere: no light at all.
            *stopped = t;
            return vec4<f32>(0.0);
        }
        let gap = length((nearest.xy - (vec2<f32>(at) + 0.5)) * texel) - reach;
        t += max(gap, least_step);
    }
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}

// `march`, through the fog up to where it stopped: what it found and β
// scaled by the share getting through, the light the fog scatters added.
fn fogged(start: vec2<f32>, way: vec2<f32>, a: f32, b: f32) -> vec4<f32> {
    var stopped = b;
    let ray = march(start, way, a, b, &stopped);
    let crossed = through_fog(fog_params, fog_field, fog_sampler, last_light, start, way, a, min(stopped, b));
    return vec4<f32>(ray.rgb * crossed.a + crossed.rgb, ray.a * crossed.a);
}

// Whether nothing blocks the line from `start` to `end`: walls, closed doors
// and things (black in the raw scene), not lights' discs; outside the area
// counts as clear.
fn clear_line(start: vec2<f32>, end: vec2<f32>) -> bool {
    let texel = params.area_size / params.scene_size;
    let least_step = min(texel.x, texel.y) * 0.5;
    let along = end - start;
    let length_of = length(along);
    if length_of < least_step {
        return true;
    }
    let way = along / length_of;
    let most = i32(direct.count.z);
    let even_step = max(length_of / max(direct.count.z, 1.0), least_step);
    let reach = length(texel) * 0.5;
    var t = 0.0;
    for (var i = 0; i < 128; i++) {
        if i >= most || t >= length_of {
            break;
        }
        let pixel = (start + way * t - params.area_min) / texel;
        if any(pixel < vec2<f32>(0.0)) || any(pixel >= params.scene_size) {
            return true;
        }
        let at = vec2<i32>(pixel);
        let found = textureLoad(raw, at, 0);
        if found.a > BLOCKS && max(found.r, max(found.g, found.b)) <= 0.0 {
            return false;
        }
        if !by_field() {
            t += even_step;
            continue;
        }
        let nearest = textureLoad(distance_field, at, 0);
        if nearest.z < 0.5 {
            return true;
        }
        let gap = length((nearest.xy - (vec2<f32>(at) + 0.5)) * texel) - reach;
        t += max(gap, least_step);
    }
    return true;
}

// The moving lights' direct light along ray `index` of `rays` at `at`, as
// that ray's share: the rays are averaged, so it is `rays` times the light.
fn direct_light(at: vec2<f32>, index: i32, rays: i32) -> vec3<f32> {
    var light = vec3<f32>(0.0);
    let count = i32(direct.count.x);
    for (var i = 0; i < MOST_DIRECT; i++) {
        if i >= count {
            break;
        }
        let to = direct.places[i].xy - at;
        let way = atan2(to.y, to.x);
        let share = ray_share(index, rays, select(way, way + 6.2831853, way < 0.0));
        if share <= 0.0 {
            continue;
        }
        let far = max(length(to), direct.count.y);
        let towards = to / max(length(to), 1e-4);
        let start = at + towards * edge_of(at, towards, length(to));
        if !clear_line(start, direct.places[i].xy) {
            continue;
        }
        let past = past_passers(passers, i, at, direct.places[i].xy);
        let through = fog_share(fog_params, fog_field, fog_sampler, at, direct.places[i].xy);
        light += direct.glows[i].rgb / far * share * through * past * f32(rays);
    }
    return light;
}

// The cascade above's probe `probe`, its directions within `index` averaged.
fn above_probe(probe: vec2<i32>, index: i32) -> vec3<f32> {
    let tile = vec2<i32>(params.next_tile);
    let branching = i32(params.branching);
    var sum = vec3<f32>(0.0);
    for (var m = 0; m < MOST_BRANCHING; m++) {
        if m >= branching {
            break;
        }
        let ray = index * branching + m;
        let texel = probe * tile + vec2<i32>(ray % tile.x, ray / tile.x);
        sum += read(textureLoad(above, texel, 0).rgb, packed());
    }
    return sum / f32(branching);
}

// The four probes above round `at`: the first and the bilinear weights.
fn corners_above(at: vec2<f32>) -> vec4<f32> {
    let spacing = params.area_size / params.next_probes;
    let place = (at - params.area_min) / spacing - 0.5;
    let low = floor(place);
    return vec4<f32>(low, place - low);
}

// Corner `corner` (0 to 3) of `corners_above`: the probe and its weight.
fn corner_of(found: vec4<f32>, corner: i32) -> vec3<f32> {
    let offset = vec2<i32>(corner % 2, corner / 2);
    let most = vec2<i32>(params.next_probes) - vec2<i32>(1);
    let probe = clamp(vec2<i32>(found.xy) + offset, vec2<i32>(0), most);
    let t = found.zw;
    let weight = mix(1.0 - t.x, t.x, f32(offset.x)) * mix(1.0 - t.y, t.y, f32(offset.y));
    return vec3<f32>(vec2<f32>(probe), weight);
}

// The cascade above's light at `at` towards the directions within `index`.
fn from_above(at: vec2<f32>, index: i32) -> vec3<f32> {
    let found = corners_above(at);
    var light = vec3<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let it = corner_of(found, corner);
        light += above_probe(vec2<i32>(it.xy), index) * it.z;
    }
    return light;
}

// The bilinear fix (`sky.w`'s 4): a ray from this interval's start to each
// of the four probes above's own interval start, each merged with that
// probe's light, then blended by the bilinear weights. Small lights no longer
// break up where cascades join, for four marches instead of one.
fn bilinear(at: vec2<f32>, way: vec2<f32>, index: i32) -> vec4<f32> {
    let found = corners_above(at);
    let spacing = params.area_size / params.next_probes;
    let start = at + way * params.interval.x;
    var merged = vec4<f32>(0.0);
    for (var corner = 0; corner < 4; corner++) {
        let it = corner_of(found, corner);
        let upper = params.area_min + (it.xy + 0.5) * spacing;
        let along = upper + way * params.interval.y - start;
        let length_of = max(length(along), 1e-4);
        let ray = fogged(start, along / length_of, 0.0, length_of);
        var light = ray.rgb;
        if ray.a > 0.0 {
            light += ray.a * above_probe(vec2<i32>(it.xy), index);
        }
        merged += vec4<f32>(light, ray.a) * it.z;
    }
    return merged;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let tile = vec2<i32>(params.tile);
    let probe = pixel / tile;
    if any(probe >= vec2<i32>(params.probes)) {
        return vec4<f32>(0.0);
    }
    let within = pixel - probe * tile;
    let index = within.y * tile.x + within.x;
    let angle = (f32(index) + 0.5) / f32(tile.x * tile.y) * TAU;
    let way = vec2<f32>(cos(angle), sin(angle));
    let spacing = params.area_size / params.probes;
    let at = params.area_min + (vec2<f32>(probe) + 0.5) * spacing;
    var start = at;
    if params.first > 0.5 {
        start += way * edge_of(at, way, params.area_size.x);
    }
    var found: vec4<f32>;
    if params.top < 0.5 && fixed_bilinearly() {
        found = bilinear(start, way, index);
    } else {
        found = fogged(start, way, params.interval.x, params.interval.y);
        if params.top < 0.5 && found.a > 0.0 {
            found = vec4<f32>(found.rgb + found.a * from_above(start, index), found.a);
        }
    }
    if params.first > 0.5 {
        // Nothing lies below cascade 0 to need its β: its alpha says whether
        // the probe is under the sky, for the sun's shadows.
        found = vec4<f32>(found.rgb + direct_light(at, index, tile.x * tile.y), 0.0);
        if sky_over(at) {
            found = vec4<f32>(found.rgb + params.sky.rgb, 1.0);
        }
    }
    return vec4<f32>(store(found.rgb, packed()), found.a);
}
