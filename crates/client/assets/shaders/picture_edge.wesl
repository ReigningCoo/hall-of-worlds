// Item pictures' lines (docs/context/client/item_art.md): over a page of models, every
// pixel within `radius` of one is black, with the model on top. Inside a model, a line
// is drawn where one thing stands in front of another, where two materials meet, and
// along sharp creases, in a dark shade of what is there. The pages and what this draws
// to are the same size, so a pixel here is the same pixel there.

import bevy_pbr::render::forward_io::VertexOutput;

// As `EdgeParams` in item_art/edge.rs, 16 bytes as WebGL 2 needs.
struct Edge {
    // How far the black edge reaches, and how wide the lines inside are, in pixels.
    radius: f32,
    line: f32,
    // How many of a page's pixels cross one unit of a picture's own space.
    pixels: f32,
    // How dark lines are: 1 black.
    dark: f32,
    tune_a: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> edge: Edge;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var models: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var models_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var shapes: texture_2d<f32>;

// How much of a pixel a model must cover to count as there.
const COVERED: f32 = 0.5;
// As in picture_shape.wesl.
const DEEP: f32 = 4.0;
// How far behind something must be, in a picture's own space, for a line.
const BEHIND: f32 = 0.07;

fn model_at(at: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(models, models_sampler, (at + 0.5) / size, 0.0);
}

fn as_srgb(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3(0.0031308));
}

struct Seen {
    facing: vec3<f32>,
    near: f32,
    // 0 where nothing has a shape: nothing at all, or only what is seen through.
    made_of: f32,
    there: bool,
}

fn seen_at(at: vec2<f32>, size: vec2<f32>) -> Seen {
    let read = textureLoad(shapes, vec2<i32>(at), 0);
    let numbers = as_srgb(read.rgb);
    let across = numbers.xy * 2.0 - 1.0;
    var seen: Seen;
    seen.facing = vec3(across, sqrt(max(1.0 - dot(across, across), 0.0)));
    seen.near = (numbers.z - 0.5) * DEEP;
    seen.made_of = round(read.a * 255.0);
    seen.there = seen.made_of > 0.0 || model_at(at, size).a >= COVERED;
    return seen;
}

// Whether a line runs at `own` against its neighbour `step` away, in pixels.
fn line_between(own: Seen, other: Seen, step: vec2<f32>) -> bool {
    if other.made_of == 0.0 {
        // Clear glass, or nothing: a line against the glass.
        return other.there;
    }
    // How much nearer the neighbour is than either surface carried on would be.
    let away = step * vec2(1.0, -1.0) / edge.pixels;
    let own_slope = -dot(own.facing.xy, away) / max(own.facing.z, 0.12);
    let other_slope = -dot(other.facing.xy, away) / max(other.facing.z, 0.12);
    let nearer = other.near - own.near;
    let behind = BEHIND * edge.tune_a.x;
    if min(nearer - own_slope, nearer - other_slope) > behind && nearer > 0.0 {
        return true;
    }
    if max(nearer - own_slope, nearer - other_slope) < -behind && nearer < 0.0 {
        return false;
    }
    // On one side only, so as wide as the others, and always the same one.
    let alike = dot(own.facing, other.facing);
    if own.made_of != other.made_of {
        // A marking lying flat on a surface has no line round it.
        return own.made_of > other.made_of && alike < 0.96;
    }
    let turned = own.facing - other.facing;
    return alike < edge.tune_a.y && turned.x * 0.37 + turned.y < 0.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(models));
    let at = floor(in.position.xy);
    let own = model_at(at, size);
    // Models were drawn over nothing, so their colour is already as over black.
    let over_black = vec4(own.rgb, 1.0);
    if own.a >= COVERED {
        let seen = seen_at(at, size);
        if seen.made_of == 0.0 || edge.line < 0.5 {
            return over_black;
        }
        let wide = i32(edge.line);
        for (var dy = -wide; dy <= wide; dy += 1) {
            for (var dx = -wide; dx <= wide; dx += 1) {
                let step = vec2(f32(dx), f32(dy));
                if dot(step, step) <= edge.line * edge.line + 0.25
                    && line_between(seen, seen_at(at + step, size), step) {
                    return vec4(own.rgb * (1.0 - edge.dark), 1.0);
                }
            }
        }
        return over_black;
    }
    // Round: every pixel whose middle is within the radius.
    let reach = i32(ceil(edge.radius));
    let most = edge.radius * edge.radius + 0.25;
    for (var dy = -reach; dy <= reach; dy += 1) {
        for (var dx = -reach; dx <= reach; dx += 1) {
            if f32(dx * dx + dy * dy) <= most && model_at(at + vec2(f32(dx), f32(dy)), size).a >= COVERED {
                return over_black;
            }
        }
    }
    return vec4(0.0);
}
