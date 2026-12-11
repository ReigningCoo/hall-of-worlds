// Liquids drawn from their looks (`dungeon_map::liquid::LiquidLook`), with no
// picture: water as rippling noise carried along the flow (murky water with
// specks floating in it), lava as small islands of crust on bright molten lava, mud as
// a thick, slow ooze with wet glossy patches and the odd bubble. Everything is worked out from where the surface
// is in the world, in cells, so neighbouring cells join without seams.
// Imported by sight_mask.wesl, which cuts liquids by the sight mask and the
// wedge like every other surface. See docs/context/client/dungeon_map.md.

// A look's numbers, as `LiquidLook::uniforms` packs them.
struct Look {
    // Kind (1 water, 2 lava, 3 mud), flow (a share of water's speed),
    // features a cell, glints.
    shape: vec4<f32>,
    // Its own colour (linear) and how much of it shines whatever the light.
    colour: vec4<f32>,
    // Its second colour (linear) and its detail: lava's crust, water's
    // floating specks, mud's glossy patches.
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
const LAVA: f32 = 2.0;

// Specks in murky water: this many a feature each way, this big.
const SPECK_GRID: f32 = 5.0;
const SPECK_SIZE: f32 = 0.09;
// Mud's bubbles: one place a cell may have one, each rising for a while
// then gone, every `BUBBLE_PERIOD` seconds or so.
const BUBBLE_PERIOD: f32 = 9.0;
const BUBBLE_RISE: f32 = 0.18;
const BUBBLE_SIZE: f32 = 0.16;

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
// Lava's crust islands: round each plate's point, as big as a disc of the
// look's detail (its share of the surface) times this, at least this far
// apart (in plates), ragged by this much noise, glowing this far in.
const CRUST_REACH: f32 = 1.06;
const CRUST_GAP: f32 = 0.12;
const CRUST_RAGGED: f32 = 0.06;
const CRUST_RIM: f32 = 0.06;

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
    var colour = mix(look.deep.rgb, look.colour.rgb, height);
    if look.deep.a > 0.0 {
        // Specks carried with the ripples' first layer, the same two copies.
        let a_specks = specks(place - along * phase_a, look.deep.a);
        let b_specks = specks(place + vec2<f32>(0.37, 0.71) - along * phase_b, look.deep.a);
        let speck = mix(b_specks, a_specks, weight);
        colour = mix(colour, look.colour.rgb * vec3<f32>(1.5, 1.4, 1.1), speck);
    }
    return LiquidTexel(colour, normal, look.shape.w * smoothstep(0.55, 0.95, height), 0.0);
}

// How much of a speck is at `at` (in features): one at most in each of the
// grid's cells, `amount` of them there.
fn specks(at: vec2<f32>, amount: f32) -> f32 {
    let place = at * SPECK_GRID;
    let cell = floor(place);
    if hash(cell + vec2<f32>(7.0, 3.0)) > amount {
        return 0.0;
    }
    let point = cell + 0.2 + hash2(cell) * 0.6;
    let size = SPECK_SIZE * (0.5 + hash(cell + vec2<f32>(1.0, 9.0)));
    return (1.0 - smoothstep(size * 0.5, size, length(place - point))) * 0.8;
}

// Mud at `at` (in cells), oozing with water's `flow` at its look's share,
// after `seconds`: broad lumps of its two colours, glossy where wet (its
// detail the share of it), slow bubbles swelling and gone.
fn mud(at: vec2<f32>, flow: vec2<f32>, seconds: f32, look: Look, up: vec3<f32>) -> LiquidTexel {
    let scale = look.shape.z;
    let place = at * scale;
    let ooze = flow * look.shape.y * RIPPLE_PERIOD * scale;
    let phase_a = fract(seconds / RIPPLE_PERIOD);
    let phase_b = fract(seconds / RIPPLE_PERIOD + 0.5);
    let weight = 1.0 - abs(2.0 * phase_a - 1.0);
    let a = ripple_slope(place, ooze, ooze * 0.7, phase_a);
    let b = ripple_slope(place + vec2<f32>(0.37, 0.71), ooze, ooze * 0.7, phase_b);
    let surface = mix(b, a, weight);
    let lumps = clamp(surface.x * 0.6 + 0.5, 0.0, 1.0);
    // Wet where the lumps lie low.
    let wet = smoothstep(1.0 - look.deep.a - 0.08, 1.0 - look.deep.a + 0.08, 1.0 - lumps);
    var colour = mix(look.colour.rgb, look.deep.rgb, lumps * 0.7 + wet * 0.3);
    var tilt = surface.yz * RIPPLE_SLOPE * 0.35;
    let bubble = bubbles(at, seconds);
    tilt += bubble.yz;
    colour = mix(colour, look.deep.rgb * 0.8, bubble.x * 0.4);
    let normal = normalize(up - vec3<f32>(tilt.x, 0.0, tilt.y));
    let glint = look.shape.w * max(wet, bubble.x);
    return LiquidTexel(colour, normal, glint, 0.0);
}

// A bubble at `at` (in cells) after `seconds`: how much of one is there and
// its dome's slope east and south. A cell's bubble swells for a while once
// in a while, in its own time, then is gone.
fn bubbles(at: vec2<f32>, seconds: f32) -> vec3<f32> {
    let cell = floor(at);
    let period = BUBBLE_PERIOD * (0.7 + 0.9 * hash(cell + vec2<f32>(5.0, 2.0)));
    let life = fract(seconds / period + hash(cell + vec2<f32>(11.0, 4.0)));
    if life > BUBBLE_RISE {
        return vec3<f32>(0.0);
    }
    let size = BUBBLE_SIZE * sin(life / BUBBLE_RISE * 3.14159);
    let middle = cell + 0.25 + hash2(cell + vec2<f32>(3.0, 8.0)) * 0.5;
    let offset = at - middle;
    let distance = length(offset);
    if distance >= size || size <= 0.0 {
        return vec3<f32>(0.0);
    }
    let rise = sqrt(1.0 - (distance / size) * (distance / size));
    let slope = -offset / (size * max(rise, 0.2)) * 0.6;
    return vec3<f32>(rise, slope);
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

// Lava's colour and glow at `place` (in plates) after `seconds`: islands of
// crust, each a plate's middle, floating on bright molten lava that swirls
// slowly darker and lighter; each island's edge glows where it is cooling.
// Churned slowly, a little anywhere, so it never lies quite still.
fn lava_at(at: vec2<f32>, seconds: f32, look: Look) -> vec4<f32> {
    let churn = vec2<f32>(
        sin(seconds * CHURN_A + at.y * 1.3),
        cos(seconds * CHURN_B + at.x * 1.1),
    );
    let place = at + churn * CHURN_REACH;
    let found = plates(place);
    // An island round each plate's point, its own size, kept apart from its
    // neighbours, ragged by noise: `inside` is how far in from its edge.
    let size = 0.75 + 0.5 * hash(found.cell + vec2<f32>(2.0, 7.0));
    let radius = sqrt(look.deep.a / 3.14159) * size * CRUST_REACH;
    let ragged = gradient_noise(place * 2.7 + vec2<f32>(5.0, 1.0)) * CRUST_RAGGED;
    let seam = found.second - found.nearest;
    let inside = min(radius + ragged - found.nearest, (seam - CRUST_GAP) * 0.5);
    let crust = smoothstep(-0.015, 0.015, inside);
    // Molten lava: orange to yellow, darker swirls drifting through it.
    let drift = vec2<f32>(sin(seconds * CHURN_B), cos(seconds * CHURN_A)) * 1.5;
    let swirl = gradient_noise(place * 0.8 + drift + churn * 0.6) * 0.5 + 0.5;
    let fleck = gradient_noise(place * 2.1 - drift * 0.7 + vec2<f32>(9.0, 4.0)) * 0.5 + 0.5;
    let pulse = 0.92 + 0.08 * sin(seconds * PULSE + hash(found.cell) * 6.2832);
    let heat = smoothstep(0.2, 0.85, swirl * 0.8 + fleck * 0.3);
    let ember = look.colour.rgb * vec3<f32>(0.85, 0.3, 0.1);
    let molten = mix(ember, look.colour.rgb * vec3<f32>(1.0, 1.08, 1.35), heat * heat) * pulse;
    let molten_glow = 0.75 + 0.25 * heat;
    // Crust: each island its own shade, glowing at its cooling rim.
    let rim = 1.0 - smoothstep(0.0, CRUST_RIM, inside);
    let shade = 0.6 + 0.8 * hash(found.cell);
    let crust_colour = mix(look.deep.rgb * shade, ember, rim * rim * 0.8);
    let colour = mix(molten, crust_colour, crust);
    let glow = mix(molten_glow, rim * rim * 0.7, crust);
    return vec4<f32>(colour, glow);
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
        if abs(look.shape.x - LAVA) < 0.5 {
            glow = (1.0 - look.deep.a) * look.colour.a;
        }
        return LiquidTexel(colour, up, 0.0, glow);
    }
    if look.shape.x > LAVA + 0.5 {
        return mud(at, flow, seconds, look, up);
    }
    if look.shape.x > WATER + 0.5 {
        return lava(at, flow, seconds, look);
    }
    return water(at, flow, seconds, look, up);
}
