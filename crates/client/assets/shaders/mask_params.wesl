// The sight mask's uniform, shared by the surfaces' fragment stage
// (`sight_mask.wesl`) and the grass's vertex stage (`grass.wesl`). Order
// matches `MaskParams` in sight_lines/material/params.rs.

struct Mask {
    origin: vec2<f32>,
    per_unit: vec2<f32>,
    // 1 only in sight, -1 only out of sight.
    side: f32,
    // 1 when a liquid moves (0: still), by Bevy's clock (`globals.time`,
    // wrapping every hour).
    flowing: f32,
    // The wedge hiding what is above the player towards the camera (`Wedge`):
    // the cosine of half its angle, 1 when on, its point and which way it
    // opens.
    wedge_cos: f32,
    wedge_on: f32,
    wedge_at: vec2<f32>,
    wedge_towards: vec2<f32>,
    // World units one repeat of the picture covers, taken from where the
    // surface is (`world_uv`); 0: the mesh's own picture coordinates.
    repeat: f32,
    // 1 for memory: the picture in sepia, each texel's lightness kept.
    sepia: f32,
    // 1 with Floor Textures off: a picture with mipmaps drawn as its average
    // colour (those without are swapped for plain copies on the CPU).
    plain: f32,
    // 1 when `relief_map` holds the picture's normal map, shaded against
    // `KEY_LIGHT` on top of the light.
    relief: f32,
    // The outside ground (`outdoor_ground`): the cell `ground_map`'s first
    // texel is for, and its cells across and down (0: not the ground).
    ground_origin: vec2<f32>,
    ground_size: vec2<f32>,
    // Where the drawing origin is, in world units on the level's own count:
    // added back to a surface's place for pictures, the ground's borders and
    // liquids, so they stay put when the origin moves.
    world_shift: vec2<f32>,
    // Heat haze (`haze.wesl`): how far, in world units, what is behind is
    // bent at most; 0 for every other surface.
    haze: f32,
    // How the surface takes radiance cascades' light (`Takes`): 0 not at all
    // (the Hall, other floors), 1 every face, 2 upright faces towards them
    // and tops beside them, 3 the sky's light alone.
    radiance: f32,
    // Mip levels of the base picture and of `ground_layers` (0: not known
    // yet): WebGL 2 has no `textureNumLevels`.
    levels: vec2<f32>,
    // World units each layer of `ground_layers` repeats over, four to a
    // vector (0: not loaded yet; less than 0: that far, but in rows that have
    // to line up, so its repeats aren't shifted).
    ground_repeat: array<vec4<f32>, 4>,
    // A liquid's look (`liquid.wesl`'s `Look`), drawn instead of a picture;
    // all 0 for other surfaces.
    liquid: array<vec4<f32>, 3>,
    // Cascade 0's tile of directions in `radiance_rays`, its gain and the
    // least light, as the gather applies them.
    rays_read: vec4<f32>,
    // The sky's light on open ground now (`rgb`); `w` 1 when radiance's
    // light is kept in 8 bits (`radiance/packing.wesl`).
    sky: vec4<f32>,
    // Where radiance's light lies (`ProbeGrid`, pinned to the world, not the
    // mask's area): its corner (`xy`) and one over its size (`zw`).
    radiance_place: vec4<f32>,
    // Grass blades (`grass.wesl`'s vertex stage): `x` 1 for grass, `y` and
    // `z` the camera distances (world units) thinning begins and ends at,
    // `w` the share of blades still drawn at the far end.
    grass: vec4<f32>,
    // What the sun's or a moon's shadow takes from the sky's light (`rgb`,
    // `sun_shade.wesl`); 0: no shadows. 304 bytes in all: WebGL 2 needs a
    // multiple of 16.
    sun_shade: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> mask: Mask;
