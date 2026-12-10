// Liquids drawn from their looks (`dungeon_map::liquid::LiquidLook`), with no
// picture: water as rippling noise carried along the flow, lava as plates of
// crust over glowing seams. Everything is worked out from where the surface
// is in the world, in cells, so neighbouring cells join without seams.
// Imported by sight_mask.wesl, which cuts liquids by the sight mask and the
// wedge like every other surface. See docs/context/client/dungeon_map.md.

// A look's numbers, as `LiquidLook::uniforms` packs them.
struct Look {
    // Kind (1 water, 2 lava), flow (a share of water's speed), features a
    // cell, glints.
    shape: vec4<f32>,
    // Its own colour (linear) and how much of it shines whatever the light.
    colour: vec4<f32>,
    // Its second colour (linear) and how much of it is crust.
    deep: vec4<f32>,
}

// What a liquid shows at one place: its colour, the normal it is lit by, a
// glint to add, and how much of the colour shines whatever the light.
struct LiquidTexel {
    colour: vec3<f32>,
    normal: vec3<f32>,
    glint: f32,
    glow: f32,
}

const WATER: f32 = 1.0;

// Water's ripples are carried along by two copies of the noise, each sliding
// for `RIPPLE_PERIOD` seconds and faded out as it starts again, half a period
// apart, so the clock's wrapping never shows (a flow map's usual trick).
const RIPPLE_PERIOD: f32 = 3.0;
// Still water drifts gently, a little each way; it flows from about a quarter
// of the slowest band's speed (`SLOWEST_FLOW` in mesh/flow.rs).
const STILL_DRIFT: f32 = 0.05;
const FLOWING_FROM: f32 = 0.03;
const SLOWEST_FLOW: f32 = 0.125;
// Lava slides the same way, each copy for `LAVA_PERIOD` seconds.
const LAVA_PERIOD: f32 = 24.0;
// How steep the ripples look.
const RIPPLE_SLOPE: f32 = 0.45;

// Lava's slow churning where it lies flat: whole turns in the hour Bevy's
// clock wraps at (2π × 23 / 3600 and 2π × 29 / 3600), so it never jumps,
// and its pulse (2π × 360 / 3600: every 10 s).
const CHURN_A: f32 = 0.040143;
const CHURN_B: f32 = 0.050615;
const CHURN_REACH: f32 = 0.22;
const PULSE: f32 = 0.628319;

// A number from 0 to 1 for a whole-numbered place (Dave Hoskins' hash without
// sine, which keeps its precision far from the origin).
fn hash(at: vec2<f32>) -> f32 {
    var p = fract(vec3<f32>(at.x, at.y, at.x) * 0.1031);
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn hash2(at: vec2<f32>) -> vec2<f32> {
    var p = fract(vec3<f32>(at.x, at.y, at.x) * vec3<f32>(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yzx + 33.33);
    return fract((p.xx + p.yz) * p.zy);
}

// Gradient noise from -1 to 1 or so, smooth everywhere.
fn gradient_noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let t = at - cell;
    let s = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let a = dot(hash2(cell) * 2.0 - 1.0, t);
    let b = dot(hash2(cell + vec2<f32>(1.0, 0.0)) * 2.0 - 1.0, t - vec2<f32>(1.0, 0.0));
    let c = dot(hash2(cell + vec2<f32>(0.0, 1.0)) * 2.0 - 1.0, t - vec2<f32>(0.0, 1.0));
    let d = dot(hash2(cell + vec2<f32>(1.0, 1.0)) * 2.0 - 1.0, t - vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y) * 1.6;
}

// Water's surface height at `at` (in features), its two layers moved by
// `first` and `second`.
fn ripples(at: vec2<f32>, first: vec2<f32>, second: vec2<f32>) -> f32 {
    let broad = gradient_noise(at + first);
    let fine = gradient_noise(at * 2.3 + second + vec2<f32>(17.0, 5.0));
    return broad * 0.65 + fine * 0.35;
}

// Water's height and slope at `at`, with both layers carried `along` and
// `across` (in features) by `phase` of a period.
fn ripple_slope(at: vec2<f32>, along: vec2<f32>, across: vec2<f32>, phase: f32) -> vec3<f32> {
    let first = -along * phase;
    let second = -across * phase;
    let step = 0.05;
    let here = ripples(at, first, second);
    let east = ripples(at + vec2<f32>(step, 0.0), first, second);
    let south = ripples(at + vec2<f32>(0.0, step), first, second);
    return vec3<f32>(here, (east - here) / step, (south - here) / step);
}

// Water at `at` (in cells), flowing `flow` (east and south, in cells a
// second) after `seconds`.
fn water(at: vec2<f32>, flow: vec2<f32>, seconds: f32, look: Look, up: vec3<f32>) -> LiquidTexel {
    let scale = look.shape.z;
    let place = at * scale;
    let flowing = smoothstep(0.0, FLOWING_FROM, length(flow));
    let still_a = vec2<f32>(0.8, 0.6) * STILL_DRIFT;
    let still_b = vec2<f32>(-0.6, 0.8) * STILL_DRIFT;
    let along = mix(still_a, flow, flowing) * RIPPLE_PERIOD * scale;
    let across = mix(still_b, flow * 1.4, flowing) * RIPPLE_PERIOD * scale;
    let phase_a = fract(seconds / RIPPLE_PERIOD);
    let phase_b = fract(seconds / RIPPLE_PERIOD + 0.5);
    let weight = 1.0 - abs(2.0 * phase_a - 1.0);
    let a = ripple_slope(place, along, across, phase_a);
    let b = ripple_slope(place + vec2<f32>(0.37, 0.71), along, across, phase_b);
    let surface = mix(b, a, weight);
    let tilt = surface.yz * RIPPLE_SLOPE;
    let normal = normalize(up - vec3<f32>(tilt.x, 0.0, tilt.y));
    let height = smoothstep(0.0, 1.0, clamp(surface.x * 0.7 + 0.5, 0.0, 1.0));
    let colour = mix(look.deep.rgb, look.colour.rgb, height);
    return LiquidTexel(colour, normal, look.shape.w * smoothstep(0.55, 0.95, height), 0.0);
}

// The nearest and second nearest of the scattered points round `at`, and the
// nearest one's cell.
struct Plates {
    nearest: f32,
    second: f32,
    cell: vec2<f32>,
}

fn plates(at: vec2<f32>) -> Plates {
    let base = floor(at);
    var found = Plates(8.0, 8.0, base);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let cell = base + vec2<f32>(f32(x), f32(y));
            let point = cell + 0.15 + hash2(cell) * 0.7;
            let distance = length(point - at);
            if distance < found.nearest {
                found.second = found.nearest;
                found.nearest = distance;
                found.cell = cell;
            } else if distance < found.second {
                found.second = distance;
            }
        }
    }
    return found;
}

// Lava's colour and glow at `place` (in plates) after `seconds`: churned
// slowly, a little anywhere, so it never lies quite still.
fn lava_at(at: vec2<f32>, seconds: f32, look: Look) -> vec4<f32> {
    let churn = vec2<f32>(
        sin(seconds * CHURN_A + at.y * 1.3),
        cos(seconds * CHURN_B + at.x * 1.1),
    );
    let place = at + churn * CHURN_REACH;
    let found = plates(place);
    let seam = found.second - found.nearest;
    let width = (1.0 - look.deep.a) * 0.45;
    let heat_noise = gradient_noise(place * 0.6 + vec2<f32>(3.0, 11.0)) * 0.5 + 0.5;
    let hot = (1.0 - smoothstep(0.0, width, seam)) * (0.75 + 0.25 * heat_noise);
    let pulse = 0.88 + 0.12 * sin(seconds * PULSE + hash(found.cell) * 6.2832);
    let glow = clamp(hot * pulse, 0.0, 1.0);
    let ember = look.colour.rgb * vec3<f32>(0.9, 0.28, 0.12);
    let fire = mix(ember, look.colour.rgb, glow * glow);
    // Each plate its own shade, darker towards its middle, where it has cooled.
    let cooled = smoothstep(0.0, 0.45, found.nearest);
    let shade = (0.55 + 0.9 * hash(found.cell) * heat_noise) * (1.25 - 0.5 * cooled);
    return vec4<f32>(mix(look.deep.rgb * shade, fire, glow), glow);
}

// Lava at `at` (in cells), crawling with water's `flow` (east and south, in
// cells a second) at the look's share of it, never faster than its share of
// the slowest band, after `seconds`: two copies sliding in turn, as water's,
// so plates never stretch where the flow changes.
fn lava(at: vec2<f32>, flow: vec2<f32>, seconds: f32, look: Look) -> LiquidTexel {
    let scale = look.shape.z;
    let speed = length(flow);
    var crawl = vec2<f32>(0.0);
    if speed > 0.0 {
        crawl = flow / speed * min(speed, SLOWEST_FLOW) * look.shape.y * LAVA_PERIOD * scale;
    }
    let phase_a = fract(seconds / LAVA_PERIOD);
    let phase_b = fract(seconds / LAVA_PERIOD + 0.5);
    let weight = 1.0 - abs(2.0 * phase_a - 1.0);
    let place = at * scale;
    let a = lava_at(place - crawl * phase_a, seconds, look);
    let b = lava_at(place - crawl * phase_b, seconds, look);
    let both = mix(b, a, weight);
    return LiquidTexel(both.rgb, vec3<f32>(0.0, 1.0, 0.0), 0.0, both.a * look.colour.a);
}

// A liquid at `at` (in cells) facing `up`, flowing `flow` (east and south, in
// cells a second) after `seconds`; `plain` draws it in its colours' average
// (Floor Textures off).
fn liquid_texel(at: vec2<f32>, flow: vec2<f32>, seconds: f32, look: Look, up: vec3<f32>, plain: bool) -> LiquidTexel {
    if plain {
        let colour = mix(look.deep.rgb, look.colour.rgb, 0.5);
        var glow = 0.0;
        if look.shape.x > WATER + 0.5 {
            glow = (1.0 - look.deep.a) * look.colour.a;
        }
        return LiquidTexel(colour, up, 0.0, glow);
    }
    if look.shape.x > WATER + 0.5 {
        return lava(at, flow, seconds, look);
    }
    return water(at, flow, seconds, look, up);
}
