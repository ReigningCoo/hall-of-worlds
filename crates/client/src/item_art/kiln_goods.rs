//! Glass and pottery's raw goods (glass and pottery plan PR 1), one cell
//! each: Sand, Soda, Lime and Grog as salt's heap in their own colours, a
//! colourant as a heap of its powder, and a glaze as a little earthenware
//! pot with the glaze's colour inside.

use bevy::prelude::*;
use shared::clay::Glaze;
use shared::glass::Colourant;
use shared::herb::Rgb;
use shared::item::ItemKind;

use super::Part;
use super::salt::heap_parts;
use super::solids::facing_camera;

/// A heap of `kind` (`Look::Solid` of Sand, Soda, Lime or Grog).
pub(super) fn raw_heap_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let colour = match kind {
        ItemKind::Sand => Color::srgb(0.86, 0.78, 0.58),
        ItemKind::Soda => Color::srgb(0.92, 0.9, 0.84),
        ItemKind::Lime => Color::srgb(0.97, 0.97, 0.95),
        // Crushed fired pottery: terracotta crumbs.
        _ => Color::srgb(0.66, 0.38, 0.26),
    };
    heap_of(colour, meshes, materials)
}

/// A colourant's heap of powder (`Look::Colourant`).
pub(super) fn colourant_parts(
    colourant: Colourant,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let Rgb(red, green, blue) = colourant.colour();
    heap_of(Color::srgb_u8(red, green, blue), meshes, materials)
}

/// Salt's heap, dull, in `colour`.
fn heap_of(
    colour: Color,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let material = materials.add(StandardMaterial {
        base_color: colour,
        perceptual_roughness: 0.95,
        reflectance: 0.1,
        ..default()
    });
    heap_parts(material, meshes)
}

/// A glaze's pot (`Look::Glaze`): an earthenware pot, its glaze showing at
/// the top.
pub(super) fn glaze_parts(
    glaze: Glaze,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let pot = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.4, 0.27),
        perceptual_roughness: 0.9,
        ..default()
    });
    let Rgb(red, green, blue) = glaze.colour();
    let inside = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(red, green, blue),
        perceptual_roughness: 0.2,
        reflectance: 0.6,
        ..default()
    });
    // Upright in the picture: z up after `facing_camera`'s tip.
    let up = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let parts = vec![
        Part {
            mesh: meshes.add(Cylinder::new(0.55, 0.9)),
            material: pot.clone(),
            transform: Transform::from_xyz(0.0, 0.0, -0.1).with_rotation(up),
        },
        Part {
            mesh: meshes.add(Torus::new(0.48, 0.62)),
            material: pot,
            transform: Transform::from_xyz(0.0, 0.0, 0.36).with_rotation(up),
        },
        Part {
            mesh: meshes.add(Cylinder::new(0.5, 0.04)),
            material: inside,
            transform: Transform::from_xyz(0.0, 0.0, 0.33).with_rotation(up),
        },
    ];
    facing_camera(parts)
}
