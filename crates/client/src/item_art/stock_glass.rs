//! Glass and clay stock (glass and pottery plan PR 1): glass as a rounded
//! cake a cell, see-through in its colour, a little shiny, with a denser rim
//! so that clear glass is seen too; clay as one damp lump filling the piece's
//! cells, in its body's colour (earthenware red, stoneware grey, porcelain
//! white).

use bevy::prelude::*;
use shared::material::Material;
use shared::stock::Stock;

use super::Part;
use super::stock::StockLook;

/// The rim of a cake of glass, seen through more of it: its colour, deeper.
fn rim_colour(glass: Color) -> Color {
    let glass = glass.to_linear();
    Color::linear_rgb(glass.red * 0.4, glass.green * 0.45, glass.blue * 0.45)
}

/// The parts of a piece of glass or clay, `None` for other stock. `cell` is
/// one cell's span in the picture.
pub(super) fn glass_or_clay_parts(
    look: StockLook,
    cell: f32,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Option<Vec<Part>> {
    let (wide, long) = (f32::from(look.cells.0), f32::from(look.cells.1));
    match look.stock {
        Stock::Glass => {
            let (colour, alpha) = match look.glass {
                Some(glass) => {
                    let shared::herb::Rgb(red, green, blue) = glass.colour();
                    (Color::srgb_u8(red, green, blue), glass.alpha())
                }
                None => (Color::srgb(0.4, 0.6, 0.35), 160),
            };
            // Never clearer than this: the picture is small.
            let alpha = f32::from(alpha).max(150.0) / 255.0;
            let rim = materials.add(StandardMaterial {
                base_color: rim_colour(colour),
                perceptual_roughness: 0.15,
                reflectance: 0.6,
                ..default()
            });
            let glass = materials.add(StandardMaterial {
                base_color: colour.with_alpha(alpha),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.08,
                reflectance: 0.7,
                ..default()
            });
            let cake = meshes.add(Cylinder::new(0.4 * cell, 0.22 * cell));
            let edge = meshes.add(Torus::new(0.37 * cell, 0.43 * cell));
            let parts = (0..look.cells.1)
                .flat_map(|row| (0..look.cells.0).map(move |column| (column, row)))
                .flat_map(|(column, row)| {
                    let x = (f32::from(column) + 0.5 - wide / 2.0) * cell;
                    let z = (f32::from(row) + 0.5 - long / 2.0) * cell;
                    [(&cake, &glass, 0.0), (&edge, &rim, 0.11 * cell)].map(|(mesh, material, y)| {
                        Part {
                            mesh: mesh.clone(),
                            material: material.clone(),
                            transform: Transform::from_xyz(x, y, z),
                        }
                    })
                })
                .collect();
            Some(parts)
        }
        Stock::Clay => {
            let base_color = match look.material {
                Material::Stoneware => Color::srgb(0.6, 0.56, 0.5),
                Material::Porcelain => Color::srgb(0.9, 0.89, 0.86),
                _ => Color::srgb(0.66, 0.37, 0.24),
            };
            let clay = materials.add(StandardMaterial {
                base_color,
                perceptual_roughness: 0.55,
                reflectance: 0.25,
                ..default()
            });
            let lump = Transform::from_scale(Vec3::new(
                0.46 * wide * cell,
                0.3 * cell,
                0.44 * long * cell,
            ));
            let knob = Transform::from_xyz(0.12 * wide * cell, 0.18 * cell, -0.05 * cell)
                .with_scale(Vec3::new(0.24, 0.16, 0.22) * wide.max(long) * cell);
            let parts = [lump, knob].map(|transform| Part {
                mesh: meshes.add(Sphere::new(1.0)),
                material: clay.clone(),
                transform,
            });
            Some(parts.into())
        }
        _ => None,
    }
}
