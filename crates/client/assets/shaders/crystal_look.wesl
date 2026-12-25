// What the Astrolabe's crystal shows, for the one in the inn's foyer
// (`crystal.wesl`) and the one on its panel (`crystal_panel.wesl`): a planet
// hanging in it, traced here from its flat picture
// (`planet_view::PlanetPicture`), so it costs only the pixels it covers. A real
// gate's planet turns in a golden glow; a broken gate's is smeared into torn
// bands that stay put while it turns, in a crystal that is cracked across; and
// with no gate it is black. Reduce Motion stills the turning and the glow: the
// smear and the cracks are shapes, and stay.

import super::ease::eased;
import super::value_noise::{fbm, noise};

struct Crystal {
    // x: turns a second (0: still), y: 1 for a real gate, 0 for none, z: how
    // far round the planet starts, in turns, w: 1 while something beyond the
    // Hall answers.
    look: vec4<f32>,
    // How smeared the planet is, 0 to 1 (`ease.wesl`).
    smear: vec4<f32>,
    // How cracked the crystal is, the same.
    cracks: vec4<f32>,
}

const TAU: f32 = 6.2831853;
const PI: f32 = 3.14159265;
// The planet's size and how deep in the crystal its middle is, in the
// window's radii; and how much the crystal bends light.
const RADIUS: f32 = 0.66;
const DEEP: f32 = 0.72;
const BENDS: f32 = 0.45;
// How far its north is tipped towards the viewer, as a sine and cosine.
const TIP: vec2<f32> = vec2<f32>(0.342, 0.94);
const SUN: vec3<f32> = vec3<f32>(-0.55, 0.45, 0.7);
const NIGHT: f32 = 0.16;
const GOLD: vec3<f32> = vec3<f32>(1.0, 0.68, 0.22);
const EMBER: vec3<f32> = vec3<f32>(0.34, 0.12, 0.09);
const DARK: vec3<f32> = vec3<f32>(0.012, 0.011, 0.018);
const DEAD: vec3<f32> = vec3<f32>(0.006, 0.006, 0.007);

// What a line of sight into the crystal meets.
struct Hit {
    colour: vec3<f32>,
    // How near the line passes its middle, in its radii (1 at its edge).
    near: f32,
}

// The planet's picture where its surface faces `normal`.
fn ground(planet: texture_2d<f32>, planet_sampler: sampler, normal: vec3<f32>, turned: f32) -> vec3<f32> {
    let tipped = vec3<f32>(
        normal.x,
        normal.y * TIP.y + normal.z * TIP.x,
        normal.z * TIP.y - normal.y * TIP.x,
    );
    let round = atan2(tipped.x, tipped.z) / TAU + turned;
    let down = acos(clamp(tipped.y, -1.0, 1.0)) / PI;
    return textureSampleLevel(planet, planet_sampler, vec2<f32>(round, down), 0.0).rgb;
}

// The planet, lit, looking from `eye` on the crystal's face along `way`, turned
// `turned` turns, its clouds `drift` along.
fn look_in(
    planet: texture_2d<f32>,
    planet_sampler: sampler,
    eye: vec2<f32>,
    way: vec3<f32>,
    turned: f32,
    drift: f32,
) -> Hit {
    let from_middle = vec3<f32>(eye, DEEP);
    let towards = dot(from_middle, way);
    let closest = from_middle - way * towards;
    let gap = length(closest) / RADIUS;
    var hit: Hit;
    hit.near = gap;
    let into = sqrt(max(1.0 - gap * gap, 0.0)) * RADIUS;
    let normal = normalize(closest - way * into);
    let day = max(dot(normal, normalize(SUN)), 0.0);
    // Clouds drift a little faster than the ground.
    let sky = vec2<f32>(atan2(normal.x, normal.z) * 1.6 + drift, normal.y * 5.0);
    let cloud = smoothstep(0.5, 0.75, fbm(sky + vec2<f32>(3.0, 8.0))) * 0.6;
    let land = mix(ground(planet, planet_sampler, normal, turned), vec3<f32>(0.85), cloud);
    let air = pow(gap, 5.0) * vec3<f32>(0.25, 0.4, 0.65) * day;
    hit.colour = land * (NIGHT + 1.15 * day) + air;
    return hit;
}

// How near a crack of the crystal is, 1 on it: straight-edged shards.
fn crack_at(at: vec2<f32>, pixel: f32) -> f32 {
    var nearest = 9.0;
    var second = 9.0;
    let p = at * 2.3 + vec2<f32>(5.3, 2.7);
    let cell = floor(p);
    for (var i = 0; i < 9; i++) {
        let other = cell + vec2<f32>(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
        let shard = other + vec2<f32>(noise(other * 7.3), noise(other * 5.1 + 40.0));
        let away = distance(p, shard);
        if away < nearest {
            second = nearest;
            nearest = away;
        } else if away < second {
            second = away;
        }
    }
    let width = 0.035 + pixel * 1.5;
    return 1.0 - smoothstep(width * 0.35, width, second - nearest);
}

// Something far beyond the Hall answering: a small light deep in the black, and
// rings of gold coming slowly out from it (still ones under Reduce Motion).
fn answering(at: vec2<f32>, pixel: f32, now: f32, moving: f32) -> vec3<f32> {
    let out = length(at);
    let coming = out * 3.0 - now * 0.35 * moving;
    let from_ring = abs(fract(coming) - 0.5) * 2.0;
    let soft = 0.35 + pixel * 6.0;
    let ring = smoothstep(1.0 - soft, 1.0, from_ring) * (1.0 - smoothstep(0.3, 1.0, out));
    let heart = exp(-out * 7.0) * (1.0 + 0.2 * sin(now * 1.1) * moving);
    let rays = noise(vec2<f32>(atan2(at.y, at.x) * 4.0, 7.0)) * exp(-out * 3.0);
    return DARK + GOLD * (heart * 1.6 + ring * 0.75 + rays * 0.35);
}

// How the crystal is looked at.
struct Looking {
    // Where on its face, from -1 to 1 each way, up being up, and how much of
    // that a pixel is.
    at: vec2<f32>,
    pixel: f32,
    // Which way the line of sight goes on, inside it.
    way: vec3<f32>,
    // How much light glances off it.
    glint: f32,
    // Bevy's clock.
    now: f32,
}

// Its colour there, not lit by anything else.
fn crystal_colour(
    crystal: Crystal,
    planet: texture_2d<f32>,
    planet_sampler: sampler,
    looking: Looking,
) -> vec3<f32> {
    let at = looking.at;
    let pixel = looking.pixel;
    let way = looking.way;
    let glint = looking.glint;
    let out = length(at);
    // A bevel's light round the edge, brighter above.
    let edge = smoothstep(0.86, 0.99, out) * (0.55 + 0.45 * at.y);

    if crystal.look.w > 0.5 {
        let moving = step(0.00001, crystal.look.x);
        let light = answering(at, pixel, looking.now, moving);
        return light + vec3<f32>(0.03, 0.03, 0.036) * (glint + edge * 0.5);
    }
    if crystal.look.y < 0.5 {
        let sheen = DEAD + vec3<f32>(0.03, 0.03, 0.036) * (glint + edge * 0.5);
        return sheen;
    }

    let smear = eased(crystal.smear, looking.now);
    let cracks = eased(crystal.cracks, looking.now);
    let drift = looking.now * crystal.look.x * 7.5;
    let turned = fract(crystal.look.z + looking.now * crystal.look.x);
    // Torn in bands across the crystal, each pushed its own way, and wavering.
    let band = noise(vec2<f32>(at.y * 9.0 + 3.0, 1.5)) - 0.5;
    let fine = noise(vec2<f32>(at.y * 31.0, at.x * 1.5 + 9.0)) - 0.5;
    let wave = noise(at * 2.6 + vec2<f32>(4.0, 11.0)) - 0.5;
    let pushed = vec2<f32>(band * 1.1 + fine * 0.35, wave * 0.5) * smear;
    var seen: Hit;
    var colour = vec3<f32>(0.0);
    var body = 0.0;
    // Drawn out along the bands: several looks, all one where it is whole.
    let looks = 5;
    for (var i = 0; i < looks; i++) {
        let along_band = (f32(i) / f32(looks - 1) - 0.5) * smear;
        seen = look_in(
            planet,
            planet_sampler,
            at + pushed + vec2<f32>(along_band * 0.55, 0.0),
            way,
            turned + along_band * 0.12,
            drift,
        );
        let soft = max(pixel * 1.5, 0.02) + smear * 0.12;
        let there = 1.0 - smoothstep(1.0 - soft, 1.0, seen.near);
        colour += seen.colour * there / f32(looks);
        body += there / f32(looks);
    }
    let grey = dot(colour, vec3<f32>(0.3, 0.6, 0.1));
    colour = mix(colour, mix(vec3<f32>(grey), EMBER, 0.4) * 0.6, smear * 0.7);

    // Gold round the planet and in from the edge, breathing slowly.
    let whole = look_in(planet, planet_sampler, at, way, turned, drift);
    let breath = 1.0 + 0.12 * sin(looking.now * 1.1) * step(0.00001, crystal.look.x);
    let halo = exp(-max(whole.near - 0.97, 0.0) * 9.0) * (1.0 - body);
    let rim = pow(out, 9.0) * 0.22;
    let gold = GOLD * (halo * 1.1 + rim) * breath;
    let ember = EMBER * (0.12 * halo + rim * 0.4);
    colour += DARK * (1.0 - body) + mix(gold, ember, smear);

    let crack = crack_at(at, pixel) * cracks;
    colour = mix(colour, vec3<f32>(0.0), crack * 0.95);
    colour += (glint * 0.5 + edge * 0.08) * vec3<f32>(0.5, 0.5, 0.55) * (1.0 - crack);
    return colour;
}
