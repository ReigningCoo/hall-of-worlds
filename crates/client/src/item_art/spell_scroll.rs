//! Spell scrolls (`Look::SpellScroll`; companions' home plan PR 6): the
//! recipe scroll's roll (`scroll.rs`) lying the other way, from top left to
//! bottom right, tied with a blue ribbon, and a glowing blue six-pointed
//! star standing on it. One picture for every spell.

use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4};

use super::Part;
use super::scroll::{RADIUS, matt, roll_parts};

/// The ribbon's blue.
const BLUE_RIBBON: (f32, f32, f32) = (0.14, 0.22, 0.62);
/// How far the star is tipped towards the camera, so it shows its front.
const TIP: f32 = 0.5;

/// A spell scroll's parts.
pub(super) fn spell_scroll_parts(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let mut parts = roll_parts(-FRAC_PI_4, BLUE_RIBBON, meshes, materials);
    parts.extend(star(meshes, materials));
    parts
}

/// Three thin bars crossing in a six-pointed star, glowing a pale blue,
/// standing on the roll's top and tipped towards the camera.
fn star(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Vec<Part> {
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.75, 1.0),
        emissive: LinearRgba::rgb(0.25, 0.45, 1.2),
        ..default()
    });
    let centre = matt(materials, (0.95, 0.97, 1.0));
    let facing = Transform::from_rotation(Quat::from_rotation_x(TIP - FRAC_PI_2));
    let on_roll = Transform::from_xyz(0.0, RADIUS + 0.32, 0.12);
    let mut parts: Vec<Part> = (0..3)
        .map(|i| Part {
            mesh: meshes.add(Cuboid::new(0.62, 0.09, 0.05)),
            material: glow.clone(),
            transform: Transform::from_rotation(Quat::from_rotation_z(i as f32 * FRAC_PI_3)),
        })
        .collect();
    parts.push(Part {
        mesh: meshes.add(Sphere::new(0.09)),
        material: centre,
        transform: Transform::IDENTITY,
    });
    parts
        .into_iter()
        .map(|part| Part {
            transform: on_roll * facing * part.transform,
            ..part
        })
        .collect()
}
