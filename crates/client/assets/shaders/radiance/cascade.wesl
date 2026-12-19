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
// probes under the sky have the sky's light themselves, from every way.

import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
import super::packing::{read, store};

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

const TAU: f32 = 6.2831853;
// The most steps any ray takes (`params.steps` may ask for fewer).
const MOST_STEPS: i32 = 64;
// The most rays above for each ray here (`branching`).
const MOST_BRANCHING: i32 = 4;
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
    if found <= BLOCKS {
        return found > SKY;
    }
    let texel = params.area_size / params.scene_size;
    for (var side = 0; side < 4; side++) {
        let way = vec2<f32>(vec2<i32>(side % 2, side / 2) * 2 - vec2<i32>(1));
        var offset = vec2<f32>(way.x, 0.0);
        if side >= 2 {
            offset = vec2<f32>(0.0, way.y);
        }
        let beside = scene_at(place + offset * texel * 2.0).a;
        if beside > SKY && beside <= BLOCKS {
            return true;
        }
    }
    return false;
}

// The light along `way` from `start` between `a` and `b`, and how much of
// what lies beyond gets through (alpha): 0 on meeting a wall or a light, or
// leaving the area.
fn march(start: vec2<f32>, way: vec2<f32>, a: f32, b: f32) -> vec4<f32> {
    let texel = params.area_size / params.scene_size;
    let least_step = min(texel.x, texel.y) * 0.5;
    // Without the field, even steps over the interval.
    let even_step = max((b - a) / max(params.steps, 1.0), least_step);
    let reach = length(texel) * 0.5;
    let indoors = roofed(start + way * a);
    var t = a;
    for (var i = 0; i < MOST_STEPS; i++) {
        if f32(i) >= params.steps || t > b {
            break;
        }
        let pixel = (start + way * t - params.area_min) / texel;
        if any(pixel < vec2<f32>(0.0)) || any(pixel >= params.scene_size) {
            return vec4<f32>(0.0);
        }
        let at = vec2<i32>(pixel);
        let found = textureLoad(scene, at, 0);
        if found.a > BLOCKS {
            return vec4<f32>(read(found.rgb, packed()), 0.0);
        }
        if indoors && found.a > SKY {
            return vec4<f32>(params.sky.rgb, 0.0);
        }
        if !by_field() {
            t += even_step;
            continue;
        }
        let nearest = textureLoad(distance_field, at, 0);
        if nearest.z < 0.5 {
            // Nothing anywhere: no light at all.
            return vec4<f32>(0.0);
        }
        let gap = length((nearest.xy - (vec2<f32>(at) + 0.5)) * texel) - reach;
        t += max(gap, least_step);
    }
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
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
        let ray = march(start, along / length_of, 0.0, length_of);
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
    var found: vec4<f32>;
    if params.top < 0.5 && fixed_bilinearly() {
        found = bilinear(at, way, index);
    } else {
        found = march(at, way, params.interval.x, params.interval.y);
        if params.top < 0.5 && found.a > 0.0 {
            found = vec4<f32>(found.rgb + found.a * from_above(at, index), found.a);
        }
    }
    if params.first > 0.5 && sky_over(at) {
        found = vec4<f32>(found.rgb + params.sky.rgb, found.a);
    }
    return vec4<f32>(store(found.rgb, packed()), found.a);
}
