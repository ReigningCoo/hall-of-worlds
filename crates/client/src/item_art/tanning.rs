//! Tanning's raw goods (leatherwork plan PR 3): Tanbark, a few curled strips
//! of rough brown oak bark; Alum, a few pale, glassy crystal lumps. The same
//! for every one; one cell each.

use bevy::prelude::*;

use super::Part;
use super::solids::facing_camera;

/// Tanbark's parts (`Look::Solid` of Tanbark), against the picture's
/// `VIEW_WIDTH` of 2.5: flattened, bent strips lying across each other.
pub(super) fn tanbark_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let outside = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.15),
        perceptual_roughness: 0.95,
        ..default()
    });
    let inside = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.42, 0.24),
        perceptual_roughness: 0.9,
        ..default()
    });
    // Strips: where, how long, which way, how bent, and whether the paler
    // inner bark shows.
    let strips = [
        (Vec3::new(-0.15, -0.2, 0.0), 1.7, 0.5, 0.25, false),
        (Vec3::new(0.2, 0.15, 0.08), 1.5, -0.7, -0.2, true),
        (Vec3::new(0.05, -0.55, 0.15), 1.2, 0.1, 0.3, false),
    ];
    let parts = strips.map(|(at, length, turn, bend, pale)| Part {
        mesh: meshes.add(Cuboid::new(0.38, length, 0.07)),
        material: if pale {
            inside.clone()
        } else {
            outside.clone()
        },
        transform: Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_z(turn) * Quat::from_rotation_x(bend)),
    });
    facing_camera(parts.into())
}

/// Alum's parts (`Look::Solid` of Alum): squashed crystal lumps, a little
/// see-through.
pub(super) fn alum_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let crystal = materials.add(StandardMaterial {
        base_color: Color::srgba(0.93, 0.94, 0.96, 0.85),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.25,
        reflectance: 0.5,
        ..default()
    });
    let lumps = [
        (Vec3::new(-0.3, -0.25, 0.0), Vec3::new(0.45, 0.4, 0.4), 0.3),
        (Vec3::new(0.35, -0.3, -0.1), Vec3::new(0.35, 0.3, 0.33), 1.3),
        (Vec3::new(0.0, 0.15, 0.05), Vec3::new(0.32, 0.3, 0.3), 2.2),
    ];
    let parts = lumps.map(|(at, scale, turn)| Part {
        // Few faces, so each lump looks cut rather than round.
        mesh: meshes.add(Sphere::new(1.0).mesh().ico(0).unwrap()),
        material: crystal.clone(),
        transform: Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_x(turn * 0.7))
            .with_scale(scale),
    });
    facing_camera(parts.into())
}
