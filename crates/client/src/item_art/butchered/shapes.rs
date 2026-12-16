//! Small helpers the organ, fat and other part drawings share: a colour, a
//! lump given by plain numbers, and a tapering curve of rods.

use bevy::prelude::*;

use super::super::herb::kit::Kit;

/// A material of this colour, a little shiny if `wet`.
pub(super) fn paint(kit: &mut Kit, (r, g, b): (u8, u8, u8), wet: bool) -> Handle<StandardMaterial> {
    kit.material(Color::srgb_u8(r, g, b), wet)
}

/// A blob at `at`, of half sizes `size`, turned `yaw` about the up axis.
pub(super) fn lump(
    kit: &mut Kit,
    paint: &Handle<StandardMaterial>,
    at: [f32; 3],
    size: [f32; 3],
    yaw: f32,
) {
    kit.blob(paint, Vec3::from(at), Vec3::from(size), (yaw, 0.0));
}

/// Rods through `points`, their radius tapering from `thick` to `thin`, with a
/// ball at each joint so the curve stays smooth.
pub(super) fn curve(
    kit: &mut Kit,
    paint: &Handle<StandardMaterial>,
    points: &[Vec3],
    thick: f32,
    thin: f32,
) {
    let last = points.len().saturating_sub(1).max(1) as f32;
    for (n, pair) in points.windows(2).enumerate() {
        let radius = thick + (thin - thick) * n as f32 / last;
        kit.rod(paint, pair[0], pair[1], radius);
        if n > 0 {
            kit.blob(paint, pair[0], Vec3::splat(radius), (0.0, 0.0));
        }
    }
}

/// Points along an arc in the ground's plane (y fixed): from angle `from` to
/// `to` (radians, 0 along +x) round `centre`, `steps` pieces.
pub(super) fn arc(centre: Vec3, radius: f32, from: f32, to: f32, steps: usize) -> Vec<Vec3> {
    (0..=steps)
        .map(|n| {
            let a = from + (to - from) * n as f32 / steps as f32;
            centre + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius)
        })
        .collect()
}
