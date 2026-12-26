// How item pictures' models are seen (`CAMERA_AT` and `CAMERA_UP` in item_art/mod.rs):
// directions along the picture's width, up it, and out of it towards the viewer.

const TOWARDS: vec3<f32> = vec3<f32>(0.0, 0.9486833, 0.3162278);
const UP: vec3<f32> = vec3<f32>(0.0, 0.3162278, -0.9486833);

fn in_picture(way: vec3<f32>) -> vec3<f32> {
    return vec3(way.x, dot(way, UP), dot(way, TOWARDS));
}
