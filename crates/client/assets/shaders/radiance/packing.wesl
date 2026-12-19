// Light kept in 8-bit pictures (radiance cascades plan PR 7): where float
// pictures can't be drawn to (WebGL 2 without `EXT_color_buffer_float`),
// Lighting's Low squeezes light of any brightness into 0 to 1 and back.
// Only the colour is squeezed: alpha is kept as it is.

// Light squeezed into 0 to 1: 1 becomes ½, ever brighter ever nearer 1.
fn pack(light: vec3<f32>) -> vec3<f32> {
    let positive = max(light, vec3<f32>(0.0));
    return positive / (positive + 1.0);
}

// Squeezed light back as it was (to a 255th's step).
fn unpack(stored: vec3<f32>) -> vec3<f32> {
    return stored / max(1.0 - stored, vec3<f32>(1.0 / 255.0));
}

// Squeezed when `packed`, else as it is.
fn store(light: vec3<f32>, packed: bool) -> vec3<f32> {
    if packed {
        return pack(light);
    }
    return light;
}

// Read back as it was when `packed`.
fn read(stored: vec3<f32>, packed: bool) -> vec3<f32> {
    if packed {
        return unpack(stored);
    }
    return stored;
}
