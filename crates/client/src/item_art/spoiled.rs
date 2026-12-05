//! Spoiled things (durability plan PR 2): Rotten Food a soft heap in murky
//! greenish brown, Waste the same heap darker, and a Spoiled Potion a dark,
//! cloudy round bottle. The same for every one of each.

use bevy::prelude::*;
use shared::durability::Spoils;
use std::f32::consts::FRAC_PI_2;

use super::Part;

/// The parts of what `spoils` became, against the picture's `VIEW_WIDTH` of 2.5.
pub(super) fn spoiled_parts(
    spoils: Spoils,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let dull = |r, g, b| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        perceptual_roughness: 1.0,
        reflectance: 0.05,
        ..default()
    };
    match spoils {
        Spoils::RottenFood => super::salt::heap_parts(materials.add(dull(0.38, 0.36, 0.2)), meshes),
        Spoils::Waste => super::salt::heap_parts(materials.add(dull(0.26, 0.2, 0.14)), meshes),
        Spoils::SpoiledPotion => potion_parts(meshes, materials),
    }
}

/// A round bottle of murky brown-green with a short neck and a cork.
fn potion_parts(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Vec<Part> {
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.27, 0.14),
        perceptual_roughness: 0.3,
        reflectance: 0.4,
        ..default()
    });
    let cork = materials.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.33, 0.2),
        perceptual_roughness: 0.9,
        ..default()
    });
    let parts = [
        (
            meshes.add(Sphere::new(0.7)),
            glass.clone(),
            Vec3::new(0.0, -0.3, 0.0),
        ),
        (
            meshes.add(Cylinder::new(0.22, 0.6)),
            glass,
            Vec3::new(0.0, 0.55, 0.0),
        ),
        (
            meshes.add(Cylinder::new(0.18, 0.25)),
            cork,
            Vec3::new(0.0, 0.95, 0.0),
        ),
    ];
    // Built standing up, then laid to face the pictures' camera, which looks
    // down from above with -z up the picture.
    let facing = Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2));
    (parts.into_iter())
        .map(|(mesh, material, at)| Part {
            mesh,
            material,
            transform: facing * Transform::from_translation(at),
        })
        .collect()
}
