//! The Whetstone (durability plan PR 5): a long, flat bar of fine grey
//! sandstone, worn a little hollow along its top face from honing. One cell.

use bevy::prelude::*;

use super::Part;

pub(super) fn whetstone_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.53, 0.5),
        perceptual_roughness: 0.95,
        ..default()
    });
    let worn = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.64, 0.6),
        perceptual_roughness: 0.7,
        ..default()
    });
    vec![
        // The bar, standing on end as tools are built, before tipping.
        Part {
            mesh: meshes.add(Cuboid::new(0.55, 1.6, 0.3)),
            material: stone,
            transform: Transform::IDENTITY,
        },
        // The honed face, a lighter strip down its front.
        Part {
            mesh: meshes.add(Cuboid::new(0.4, 1.4, 0.02)),
            material: worn,
            transform: Transform::from_xyz(0.0, 0.0, 0.16),
        },
    ]
}
