//! Planks by their cut (woodwork plan PR 5), a piece a row the length of the
//! picture, the camera looking down with -z up the picture: a Board flat and
//! thin; a Stave riven, deeper than wide, with a strip of bark along its
//! back; a Billet thick and square, barked too; a Shaft round. End grain
//! darker.

use bevy::prelude::*;
use shared::woodwork::Blank;

use super::super::Part;
use super::StockLook;

/// The bark left on a riven piece's back.
const BARK: Color = Color::srgb(0.27, 0.2, 0.14);

/// A plank's parts, `cell` the picture's units a cell; `colours` its wood
/// and the same darker, for end grain.
pub(super) fn plank_parts(
    look: StockLook,
    cell: f32,
    (wood, darker): (&Handle<StandardMaterial>, &Handle<StandardMaterial>),
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (wide, long) = (f32::from(look.cells.0), f32::from(look.cells.1));
    let length = 0.96 * wide * cell;
    let cut = look.cut.unwrap_or_default();
    let bark = materials.add(StandardMaterial {
        base_color: BARK,
        perceptual_roughness: 1.0,
        reflectance: 0.05,
        ..default()
    });
    let mut parts = Vec::new();
    let mut add = |mesh: Mesh, material: &Handle<StandardMaterial>, transform: Transform| {
        parts.push(Part {
            mesh: meshes.add(mesh),
            material: material.clone(),
            transform,
        });
    };
    for row in 0..look.cells.1 {
        let z = (f32::from(row) + 0.5 - long / 2.0) * cell;
        let end_at = Vec3::new(length / 2.0, 0.0, z);
        match cut {
            Blank::Board => {
                add(
                    Cuboid::new(length, 0.12 * cell, 0.8 * cell).into(),
                    wood,
                    Transform::from_xyz(0.0, 0.0, z),
                );
                add(
                    Cuboid::new(0.02 * cell, 0.12 * cell, 0.8 * cell).into(),
                    darker,
                    Transform::from_translation(end_at),
                );
            }
            Blank::Stave | Blank::Billet => {
                // A stave thin across and tall, a billet thick and square.
                let (tall, deep) = match cut {
                    Blank::Stave => (0.42 * cell, 0.3 * cell),
                    _ => (0.55 * cell, 0.62 * cell),
                };
                let lean = Quat::from_rotation_x(-0.35);
                let at = Transform::from_xyz(0.0, tall / 2.0, z).with_rotation(lean);
                add(Cuboid::new(length, tall, deep).into(), wood, at);
                let end =
                    Transform::from_translation(end_at + Vec3::Y * tall / 2.0).with_rotation(lean);
                add(Cuboid::new(0.02 * cell, tall, deep).into(), darker, end);
                // Bark along its back edge, the top towards the camera.
                let strip = Vec3::new(0.0, tall / 2.0, -deep / 2.0);
                let bark_at = at.transform_point(strip);
                add(
                    Cuboid::new(length * 0.98, 0.1 * cell, 0.1 * cell).into(),
                    &bark,
                    Transform::from_translation(bark_at).with_rotation(lean),
                );
            }
            Blank::Shaft => {
                let radius = 0.2 * cell;
                let along = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                add(
                    Cylinder::new(radius, length).into(),
                    wood,
                    Transform::from_xyz(0.0, radius, z).with_rotation(along),
                );
                add(
                    Cylinder::new(radius * 0.98, 0.02 * cell).into(),
                    darker,
                    Transform::from_translation(end_at + Vec3::Y * radius).with_rotation(along),
                );
            }
        }
    }
    parts
}
