// Moving lights as direct light (`radiance/direct.rs`): lanterns, others'
// lights, Darkvision's grey and missiles are no discs in the scene. Each of
// cascade 0's probes gets each one's light by formula instead, if nothing
// blocks the line to it, put into the two rays either side of the way to
// it. The coarser cascades never see them, so a moving light's light can't
// break up where cascades join; floors, walls, models and bounces read it
// from cascade 0 as any other light.

const MOST_DIRECT: i32 = 16;

struct Direct {
    // `x` how many lights; `y` the nearest a light is counted from, in world
    // units; `z` how many steps a line is checked in, at most.
    count: vec4<f32>,
    // Each light's place (`xy`, world `x` and `z`).
    places: array<vec4<f32>, 16>,
    // Each light's glow: its light at one world unit (it falls as 1 / d).
    glows: array<vec4<f32>, 16>,
}

// The share of one of `rays` rays, `index`, in the way `way` (radians): the
// two rays either side of it split it by how near each is.
fn ray_share(index: i32, rays: i32, way: f32) -> f32 {
    let at = way / 6.2831853 * f32(rays) - 0.5;
    let low = i32(floor(at));
    let t = at - floor(at);
    let first = ((low % rays) + rays) % rays;
    let second = (first + 1) % rays;
    var share = 0.0;
    if index == first {
        share += 1.0 - t;
    }
    if index == second {
        share += t;
    }
    return share;
}
