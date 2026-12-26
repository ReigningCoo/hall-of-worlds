// Item pictures' paint (item_art/paint.rs): a few flat tones of the part's colour with
// hard edges between them, lit from the picture's top right, with a glint on what is
// shiny and bands of light on metal.

import bevy_pbr::render::forward_io::VertexOutput;
import super::picture_view::in_picture;

struct Paint {
    colour: vec4<f32>,
    finish: vec4<f32>,
    glow: vec4<f32>,
    place: vec4<f32>,
    tune_a: vec4<f32>,
    tune_b: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> paint: Paint;

// 0 below `at`, 1 above, with an edge a pixel or so wide (or `soft`).
fn step_at(value: f32, at: f32, soft: f32) -> f32 {
    let wide = max(fwidth(value) * 0.8, soft);
    return smoothstep(at - wide, at + wide, value);
}

// A tone of a colour: darker ones richer, lighter ones paler. `level` is as the eye
// sees it, 1 the colour itself.
fn tone(colour: vec3<f32>, level: f32) -> vec3<f32> {
    let grey = dot(colour, vec3(0.2126, 0.7152, 0.0722));
    if level <= 1.0 {
        let rich = max(mix(vec3(grey), colour, 1.0 + 0.35 * (1.0 - level)), vec3(0.0));
        let cool = mix(vec3(0.86, 0.92, 1.12), vec3(1.0), level);
        return rich * cool * pow(level, 2.2);
    }
    // Paler without losing its hue: gold turns yellow, not pink.
    let lighter = pow(max(colour, vec3(0.002)), vec3(1.0 / (1.0 + (level - 1.0) * 1.6)));
    return mix(lighter, vec3(1.0), clamp((level - 1.0) * 0.25, 0.0, 1.0));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var colour = paint.colour;
    @if(VERTEX_COLORS) {
        colour *= in.color;
    }
    var facing = in_picture(normalize(in.world_normal));
    if !front {
        facing = -facing;
    }
    // tune_a: x light from the left, y soft edges, z contrast, w colour strength.
    // tune_b: x metal's bands (0 off), y streaks on flat metal, z glints' size.
    let side = select(1.0, -1.0, paint.tune_a.x > 0.5);
    let light = normalize(vec3(0.55 * side, 0.75, 0.6));
    let soft = paint.tune_a.y;
    let contrast = paint.tune_a.z;
    let grey = dot(colour.rgb, vec3(0.2126, 0.7152, 0.0722));
    var own = max(mix(vec3(grey), colour.rgb, paint.tune_a.w), vec3(0.0));
    // Grey metals bluer and deeper, as steel is usually drawn.
    let plain = 1.0 - smoothstep(0.05, 0.3, (max(own.r, max(own.g, own.b)) - min(own.r, min(own.g, own.b))) / max(max(own.r, max(own.g, own.b)), 0.001));
    if paint.finish.x > 0.25 {
        own *= mix(vec3(1.0), vec3(0.42, 0.62, 0.86), plain * paint.tune_b.w);
    }
    if paint.finish.z > 0.5 {
        return vec4(own, colour.a);
    }
    let metal = paint.finish.x;
    let rough = paint.finish.y;
    let flat_face = 1.0 - smoothstep(0.0, 0.02, length(fwidth(facing)));

    // Matte: shadow, shade, itself and lit.
    let lit = dot(facing, light) * 0.5 + 0.5;
    var level = 0.52;
    level += 0.24 * step_at(lit, 0.36, soft);
    level += 0.24 * step_at(lit, 0.62, soft);
    level += 0.16 * step_at(lit, 0.92, soft);
    level += (lit - 0.65) * 0.16;

    if metal > 0.25 && paint.tune_b.x > 0.5 {
        // Metal shows what is round it: a dark ground, a bright line at the horizon's
        // edge, a mid sky and a bright lamp.
        let back = 2.0 * facing.z * facing - vec3(0.0, 0.0, 1.0);
        let high = dot(back, light);
        var shine = 0.5;
        shine += 0.24 * step_at(high, -0.45, soft);
        shine += 0.22 * step_at(high, -0.05, soft);
        shine += 0.20 * step_at(high, 0.42, soft);
        shine -= 0.22 * step_at(high, 0.62, soft);
        shine += 0.40 * step_at(high, 0.80, soft);
        shine += high * 0.06;
        // A flat face shows one thing all over, so it goes by how it is lit.
        level = mix(shine, 0.72 + (lit - 0.5) * 0.7, flat_face);
        // Slanting streaks of light across flat faces.
        let at = in_picture((in.world_position.xyz - paint.place.xyz) / paint.place.w);
        let across = at.x * 0.8 * side + at.y * 0.6;
        let wave = fract(across * 0.55 + 0.32);
        let streak = step_at(wave, 0.42, 0.004) * (1.0 - step_at(wave, 0.60, 0.004))
            + step_at(wave, 0.65, 0.004) * (1.0 - step_at(wave, 0.70, 0.004));
        level += streak * 0.3 * paint.tune_b.y * flat_face * (1.0 - rough * 0.8);
    }
    level = 1.0 + (level - 1.0) * contrast;
    var shown = tone(own, level);

    // The glint: small and hard on what is smooth, none on what is rough.
    let gloss = clamp((0.72 - rough) / 0.5, 0.0, 1.0);
    let half_way = normalize(light + vec3(0.0, 0.0, 1.0));
    let glint = step_at(dot(facing, half_way), 1.0 - 0.055 * paint.tune_b.z * (0.4 + rough), soft * 0.3);
    shown = mix(shown, vec3(1.0), glint * gloss * 0.85 * (1.0 - flat_face * 0.8));
    return vec4(shown + paint.glow.rgb * 0.5, colour.a);
}
