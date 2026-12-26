//! The Backpack: a tall leather sack, its flap folded down over the front and
//! fastened with two buckled straps, a rolled blanket tied across the top and a
//! pocket below, with the shoulder straps showing at either side. Three cells wide by four long.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use super::Part;

/// How far either side of the middle the buckled straps are.
const STRAPS: f32 = 0.36;

/// The Backpack's parts (`Look::Backpack`), against the picture's `VIEW_WIDTH`
/// of 2.5 along its longest side, so up to about 1.8 wide.
pub(super) fn backpack_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let mut matte = |red, green, blue| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(red, green, blue),
            perceptual_roughness: 0.85,
            reflectance: 0.1,
            ..default()
        })
    };
    let leather = matte(0.5, 0.33, 0.18);
    let flap = matte(0.36, 0.22, 0.12);
    let strap = matte(0.24, 0.14, 0.08);
    let blanket = matte(0.5, 0.52, 0.4);
    let brass = matte(0.82, 0.66, 0.32);
    let mut parts = vec![
        // The body, fuller at the bottom.
        Part {
            mesh: meshes.add(Capsule3d::new(0.62, 0.6)),
            material: leather.clone(),
            transform: Transform::from_xyz(0.0, -0.3, 0.0).with_scale(Vec3::new(1.15, 0.92, 0.6)),
        },
        // The pocket low on the front.
        Part {
            mesh: meshes.add(Sphere::new(0.45)),
            material: leather,
            transform: Transform::from_xyz(0.0, -0.72, 0.3).with_scale(Vec3::new(1.1, 0.6, 0.45)),
        },
        // The flap over the top, standing a little proud of the front.
        Part {
            mesh: meshes.add(Sphere::new(0.7)),
            material: flap,
            transform: Transform::from_xyz(0.0, 0.25, 0.08).with_scale(Vec3::new(1.08, 0.75, 0.62)),
        },
        // The blanket rolled across the top.
        Part {
            mesh: meshes.add(Cylinder::new(0.24, 1.6)),
            material: blanket,
            transform: Transform::from_xyz(0.0, 0.86, 0.0)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
        },
    ];
    for side in [-1.0, 1.0] {
        let across = STRAPS * side;
        parts.extend([
            // Round the blanket.
            Part {
                mesh: meshes.add(Cylinder::new(0.27, 0.1)),
                material: strap.clone(),
                transform: Transform::from_xyz(across, 0.86, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
            },
            // Down over the flap to its buckle.
            Part {
                mesh: meshes.add(Cuboid::new(0.1, 0.95, 0.05)),
                material: strap.clone(),
                transform: Transform::from_xyz(across, 0.13, 0.5),
            },
            Part {
                mesh: meshes.add(Cuboid::new(0.2, 0.16, 0.06)),
                material: brass.clone(),
                transform: Transform::from_xyz(across, -0.3, 0.54),
            },
            // The shoulder strap, bowing out behind.
            Part {
                mesh: meshes.add(Torus::new(0.45, 0.55)),
                material: strap.clone(),
                transform: Transform::from_xyz(0.45 * side, -0.25, -0.25)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::new(0.75, 1.0, 1.3)),
            },
        ]);
    }
    // Built standing up, then turned to face the pictures' camera, which looks
    // down from above with -z up the picture.
    let facing = Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2));
    parts
        .into_iter()
        .map(|part| Part {
            transform: facing * part.transform,
            ..part
        })
        .collect()
}
