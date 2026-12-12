// What moves in a potion's liquid, drawn over its still picture inside the liquid's
// mask: lava-lamp blobs, a swirl of the second colour, big bubbles, rising fizz and
// twinkling sparkles. Placed from the liquid's seed alone, so equal liquids move
// alike; timed by Bevy's clock, so the material never changes from frame to frame.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;

struct Motion {
    main: vec4<f32>,
    second: vec4<f32>,
    blob: vec4<f32>,
    // The liquid's box in the picture: left, top, right, bottom.
    area: vec4<f32>,
    // 1 for each that moves: fizz, bubbles, sparkles, swirl.
    features: vec4<f32>,
    // Blobs, the seed, 1 to hold still, unused.
    more: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> motion: Motion;
@group(1) @binding(1) var mask: texture_2d<f32>;
@group(1) @binding(2) var mask_sampler: sampler;

const TAU: f32 = 6.2831855;
const PI: f32 = 3.1415927;
// The moment shown while held still (Reduce Motion).
const STILL_AT: f32 = 3.7;
// How solid the whole overlay is at most, so the glass in front still reads.
const MOST: f32 = 0.9;
const BLOBS: u32 = 4u;
const BUBBLES: u32 = 7u;
const THREADS: u32 = 5u;
const SPARKLES: u32 = 9u;

// What has been drawn so far, its colour times its alpha, and its alpha.
struct Paint {
    rgb: vec3<f32>,
    a: f32,
}

fn over(paint: Paint, colour: vec3<f32>, a: f32) -> Paint {
    return Paint(colour * a + paint.rgb * (1.0 - a), a + paint.a * (1.0 - a));
}

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A number from 0 to 1 for this thing (`i`) and this property of it (`k`).
fn rand(i: u32, k: u32) -> f32 {
    let seed = u32(motion.more.y);
    return f32(pcg(seed ^ pcg(i * 977u + k * 31u + 17u))) / 4294967295.0;
}

fn between(low: f32, high: f32, share: f32) -> f32 {
    return low + (high - low) * share;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let solid = textureSampleLevel(mask, mask_sampler, uv, 0.0).a;
    let inside = smoothstep(0.3, 0.9, solid);
    if inside <= 0.0 {
        return vec4(0.0);
    }
    let t = select(globals.time, STILL_AT, motion.more.z > 0.5);
    let low = motion.area.xy;
    let size = max(motion.area.zw - low, vec2(1e-4));
    // A place in the liquid's box (0 to 1 across, 0 at the bottom to 1 at the top),
    // and back to the picture.
    let here = vec2((uv.x - low.x) / size.x, 1.0 - (uv.y - low.y) / size.y);
    let unit = size.y;
    var paint = Paint(vec3(0.0), 0.0);
    let main = motion.main.rgb;
    let white = vec3(1.0);

    // Lava-lamp blobs, rising and sinking slowly, merging where they meet.
    if motion.more.x > 0.5 {
        var field = 0.0;
        for (var i = 0u; i < BLOBS; i += 1u) {
            let across = between(0.25, 0.75, rand(i, 0u)) + 0.05 * sin(t * 0.3 + f32(i));
            let speed = between(0.22, 0.4, rand(i, 1u));
            let height = 0.5 + 0.36 * sin(t * speed + rand(i, 2u) * TAU);
            let radius = unit * between(0.11, 0.16, rand(i, 3u));
            let centre = vec2(low.x + size.x * across, low.y + size.y * (1.0 - height));
            let gap = (uv - centre) * vec2(1.0, 0.75);
            field += radius * radius / max(dot(gap, gap), 1e-6);
        }
        let colour = mix(motion.blob.rgb, white, 0.25 * smoothstep(1.5, 3.0, field));
        paint = over(paint, colour, 0.85 * smoothstep(0.85, 1.15, field));
    }

    // The swirl: a ribbon of the second colour curling up, its curl moving.
    if motion.features.w > 0.5 && here.y > 0.05 && here.y < 0.95 {
        let phase = rand(40u, 0u) * TAU;
        let angle = here.y * 7.5 + phase - t * 0.9;
        let centre = low.x + size.x * (0.5 + 0.3 * sin(angle));
        let slope = size.x * 0.3 * 7.5 * cos(angle) / size.y;
        let gap = abs(uv.x - centre) / sqrt(1.0 + slope * slope);
        let thick = unit * 0.045 * (0.45 + 0.55 * sin(here.y * PI));
        paint = over(paint, motion.second.rgb, 0.8 * smoothstep(thick, thick * 0.4, gap));
    }

    // Big bubbles, rising with a sway and popping at the top.
    if motion.features.y > 0.5 {
        for (var i = 0u; i < BUBBLES; i += 1u) {
            let period = between(4.0, 7.5, rand(i, 10u));
            let life = fract(t / period + rand(i, 11u));
            let across = between(0.18, 0.82, rand(i, 12u)) + 0.05 * sin(t * 1.4 + f32(i) * 2.1);
            let height = 0.06 + life * 0.88;
            let pop = smoothstep(0.88, 1.0, life);
            let radius = unit * between(0.05, 0.085, rand(i, 13u)) * (1.0 + 0.4 * pop);
            let fade = smoothstep(0.0, 0.08, life) * (1.0 - pop);
            let centre = vec2(low.x + size.x * across, low.y + size.y * (1.0 - height));
            let gap = length(uv - centre);
            let body = smoothstep(radius, radius * 0.8, gap);
            let rim = body * smoothstep(radius * 0.55, radius * 0.95, gap);
            let shine = smoothstep(radius * 0.3, radius * 0.1, length(uv - centre + radius * vec2(0.35)));
            paint = over(paint, mix(main, white, 0.75), 0.22 * body * fade);
            paint = over(paint, mix(main, vec3(0.0), 0.35), 0.6 * rim * fade);
            paint = over(paint, white, 0.9 * shine * fade);
        }
    }

    // Fizz: threads of tiny bubbles rising steadily, wobbling, gone at the top.
    if motion.features.x > 0.5 {
        let spacing = 0.1;
        for (var i = 0u; i < THREADS; i += 1u) {
            let across = between(0.15, 0.85, rand(i, 20u));
            let speed = between(0.18, 0.3, rand(i, 21u));
            let offset = rand(i, 22u);
            let risen = t * speed + offset;
            let n = round((here.y - risen) / spacing);
            let height = n * spacing + risen;
            let wobble = 0.025 * sin(height * 23.0 + n + f32(i));
            let radius = unit * 0.02 * (0.6 + 0.7 * height);
            let centre = vec2(low.x + size.x * (across + wobble), low.y + size.y * (1.0 - height));
            let fade = smoothstep(-0.02, 0.06, height) * (1.0 - smoothstep(0.84, 0.97, height));
            let dot_here = smoothstep(radius, radius * 0.45, length(uv - centre));
            paint = over(paint, mix(main, white, 0.9), 0.9 * dot_here * fade);
        }
    }

    // Sparkles: a dot crossed by two slivers, twinkling in and out, drifting.
    if motion.features.z > 0.5 {
        for (var i = 0u; i < SPARKLES; i += 1u) {
            let drift = 0.02 * vec2(sin(t * 0.45 + f32(i)), cos(t * 0.35 + f32(i) * 1.7));
            let at = vec2(between(0.15, 0.85, rand(i, 30u)), between(0.1, 0.9, rand(i, 31u))) + drift;
            let centre = vec2(low.x + size.x * at.x, low.y + size.y * (1.0 - at.y));
            let rate = between(1.4, 3.0, rand(i, 32u));
            let twinkle = pow(max(0.0, sin(t * rate + rand(i, 33u) * TAU)), 3.0);
            let radius = unit * between(0.014, 0.024, rand(i, 34u));
            let gap = (uv - centre) / radius;
            let dot_here = smoothstep(1.0, 0.4, length(gap));
            let long = 3.2;
            let thin = 0.4;
            let flat = gap.x * gap.x / (long * long) + gap.y * gap.y / (thin * thin);
            let upright = gap.y * gap.y / (long * long) + gap.x * gap.x / (thin * thin);
            let slivers = smoothstep(1.0, 0.25, min(flat, upright));
            paint = over(paint, vec3(1.0, 0.97, 0.8), max(dot_here, slivers) * twinkle);
        }
    }

    if paint.a <= 0.0 {
        return vec4(0.0);
    }
    return vec4(paint.rgb / paint.a, paint.a * inside * MOST);
}
