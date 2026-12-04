//! Dyeing's raw goods (tailoring plan PR 1): a bought dyestuff as a little
//! heap of crumbs, dried insects, petals or cakes in its own colour (murex a
//! single tiny lump, galls a few round balls); Alum Stone a rough, pinkish
//! grey lump of rock. One cell each.

use bevy::prelude::*;
use shared::dyestuff::Dyestuff;

use super::Part;
use super::solids::facing_camera;

/// A dyestuff's parts (`Look::Dyestuff`), against the picture's `VIEW_WIDTH`
/// of 2.5.
pub(super) fn dyestuff_parts(
    dyestuff: Dyestuff,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let shared::herb::Rgb(red, green, blue) = dyestuff.dyeing().colour;
    let colour = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(red, green, blue),
        perceptual_roughness: 0.85,
        ..default()
    });
    // Where each piece lies and how big it is.
    let pieces: &[(Vec3, f32)] = match dyestuff {
        Dyestuff::MurexPurple => &[(Vec3::ZERO, 0.22)],
        Dyestuff::OakGalls => &[
            (Vec3::new(-0.35, -0.2, 0.0), 0.32),
            (Vec3::new(0.3, -0.25, 0.0), 0.3),
            (Vec3::new(0.0, 0.25, 0.05), 0.34),
        ],
        // A cake of indigo, broken in two.
        Dyestuff::Indigo => &[
            (Vec3::new(-0.3, 0.0, 0.0), 0.42),
            (Vec3::new(0.35, 0.05, 0.0), 0.36),
        ],
        _ => &[
            (Vec3::new(-0.4, -0.3, 0.0), 0.16),
            (Vec3::new(-0.1, -0.35, 0.0), 0.17),
            (Vec3::new(0.25, -0.3, 0.0), 0.15),
            (Vec3::new(0.45, -0.05, 0.0), 0.16),
            (Vec3::new(-0.3, 0.05, 0.06), 0.17),
            (Vec3::new(0.05, 0.0, 0.08), 0.18),
            (Vec3::new(-0.05, 0.35, 0.04), 0.16),
            (Vec3::new(0.3, 0.3, 0.02), 0.15),
        ],
    };
    // Galls are round; the rest squashed, with few faces.
    let round = dyestuff == Dyestuff::OakGalls;
    let parts = pieces.iter().enumerate().map(|(at, &(place, size))| {
        let squash = if round { 1.0 } else { 0.6 };
        let mesh = match round {
            true => meshes.add(Sphere::new(1.0)),
            false => meshes.add(Sphere::new(1.0).mesh().ico(0).unwrap()),
        };
        Part {
            mesh,
            material: colour.clone(),
            transform: Transform::from_translation(place)
                .with_rotation(Quat::from_rotation_z(at as f32 * 1.3))
                .with_scale(Vec3::new(size, size, size * squash)),
        }
    });
    facing_camera(parts.collect())
}

/// Alum Stone's parts (`Look::Solid` of Alum Stone): one rough lump.
pub(super) fn alum_stone_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let rock = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.66, 0.64),
        perceptual_roughness: 0.95,
        ..default()
    });
    let lumps = [
        (Vec3::new(-0.1, 0.0, 0.0), Vec3::new(0.8, 0.65, 0.5), 0.4),
        (Vec3::new(0.35, -0.3, 0.05), Vec3::new(0.35, 0.3, 0.3), 1.9),
    ];
    let parts = lumps.map(|(at, scale, turn)| Part {
        mesh: meshes.add(Sphere::new(1.0).mesh().ico(0).unwrap()),
        material: rock.clone(),
        transform: Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_x(turn * 0.7))
            .with_scale(scale),
    });
    facing_camera(parts.into())
}
