//! Stock (`shared::stock`, crafting foundations PR 1): simple pictures of the
//! in-between materials crafts work from, filling the piece's cells, which
//! grow with its grams. Ingots as bars, one a cell; leather as a flat hide
//! with its top rolled; cloth as a folded bolt; thread as skeins, one a cell;
//! planks as long boards, one a row; abrasives as heaps of grit; raw fibre as fluffy tufts, one a cell;
//! glass and clay (`stock_glass.rs`). Coloured by the metal, tannage, fibre or
//! wood; a plank by its cut (`woodwork::Blank`: a board, a riven stave, a
//! thick billet, a round shaft; `plank.rs`). Work pieces (`shared::craft`)
//! as the stock of their material.

use bevy::prelude::*;
use shared::clothing::Pattern;
use shared::glass::GlassColour;
use shared::herb::Rgb;
use shared::item::Item;
use shared::material::{Category, Material};
use shared::stock::{Stock, StockForm};
use shared::woodwork::Blank;

use super::Part;

mod plank;

/// How a piece of stock looks: which, of what, and its cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StockLook {
    pub stock: Stock,
    pub material: Material,
    pub cells: (u8, u8),
    /// A plank's cut (a Board for one without), `None` for other stock.
    pub cut: Option<Blank>,
    /// Glass's colour (glass and pottery plan PR 1), `None` for other stock.
    pub glass: Option<GlassColour>,
    /// The colour fibre, thread or cloth was dyed; `None` for its own.
    pub dyed: Option<Rgb>,
    /// Patterned cloth's second colour, as its middle fold; `None` for one
    /// colour.
    pub contrast: Option<Rgb>,
}

impl StockLook {
    /// A piece of stock's look, a work piece drawn as the stock of its
    /// material in its cells (until crafts draw their blanks), or `None` for
    /// anything else.
    pub fn of(item: &Item) -> Option<Self> {
        if let Some(work) = item.work() {
            let shape = work.shape();
            return Some(Self {
                stock: Stock::ALL
                    .into_iter()
                    .find(|stock| stock.takes(work.material))?,
                material: work.material,
                cells: (shape.width, shape.height),
                cut: None,
                glass: None,
                dyed: None,
                contrast: None,
            });
        }
        let stock = item.stock()?;
        let shape = stock.shape();
        Some(Self {
            stock: stock.stock,
            material: stock.material,
            cells: (shape.width, shape.height),
            cut: item.wood_cut().map(|cut| cut.blank),
            glass: stock.glass_colour(),
            dyed: (stock.textile.as_ref()).and_then(|textile| textile.colour),
            contrast: second_colour(stock),
        })
    }
}

/// Patterned cloth's second colour, the fibre's own when it was woven from
/// undyed thread; `None` for anything of one colour.
fn second_colour(stock: &StockForm) -> Option<Rgb> {
    let textile = stock.textile.as_ref()?;
    let patterned = textile.pattern.is_some_and(|one| one != Pattern::Plain);
    patterned.then(|| {
        (textile.contrast).unwrap_or_else(|| rgb_of(super::armour::colour_of(stock.material)))
    })
}

/// A colour in whole parts, to compare looks by.
fn rgb_of(colour: Color) -> Rgb {
    let [red, green, blue, _] = colour.to_srgba().to_u8_array();
    Rgb(red, green, blue)
}

/// What the picture spans along its longer side (`VIEW_WIDTH` of 2.5).
const SPAN: f32 = 2.5;

/// A piece's parts (`Look::Stock`), the picture's camera looking down with -z
/// up the picture.
pub(super) fn stock_parts(
    look: StockLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (wide, long) = (f32::from(look.cells.0), f32::from(look.cells.1));
    let cell = SPAN / wide.max(long);
    if let Some(parts) = super::stock_glass::glass_or_clay_parts(look, cell, meshes, materials) {
        return parts;
    }
    let mut plain = material_of(look.material);
    if let Some(Rgb(red, green, blue)) = look.dyed {
        plain.base_color = Color::srgb_u8(red, green, blue);
    }
    let second = match look.contrast {
        Some(Rgb(red, green, blue)) => Color::srgb_u8(red, green, blue),
        None => plain.base_color.darker(0.12),
    };
    let darker = materials.add(StandardMaterial {
        base_color: second,
        ..plain.clone()
    });
    let material = materials.add(plain);
    // The middle of each cell, in rows from the top of the picture.
    let cells = (0..look.cells.1).flat_map(|row| {
        (0..look.cells.0).map(move |column| {
            let x = (f32::from(column) + 0.5 - wide / 2.0) * cell;
            let z = (f32::from(row) + 0.5 - long / 2.0) * cell;
            Vec3::new(x, 0.0, z)
        })
    });
    let part = |mesh, material: &Handle<StandardMaterial>, transform| Part {
        mesh,
        material: material.clone(),
        transform,
    };
    match look.stock {
        // A bar a cell, its top narrower than its foot.
        Stock::Ingot => cells
            .flat_map(|at| {
                let foot = Cuboid::new(0.8 * cell, 0.18 * cell, 0.45 * cell);
                let top = Cuboid::new(0.68 * cell, 0.12 * cell, 0.33 * cell);
                [
                    part(meshes.add(foot), &material, Transform::from_translation(at)),
                    part(
                        meshes.add(top),
                        &darker,
                        Transform::from_translation(at + Vec3::Y * 0.15 * cell),
                    ),
                ]
            })
            .collect(),
        // A few big scales a cell, overlapping, each a flattened dome.
        Stock::DragonScales => cells
            .flat_map(|at| {
                [
                    (-0.2, -0.22),
                    (0.2, -0.2),
                    (0.0, 0.02),
                    (-0.19, 0.24),
                    (0.21, 0.26),
                ]
                .into_iter()
                .enumerate()
                .map(move |(n, (x, z))| {
                    let at = at + Vec3::new(x, 0.04 * n as f32, z) * cell;
                    (
                        n,
                        Transform::from_translation(at)
                            .with_scale(Vec3::new(0.2, 0.05, 0.27) * cell),
                    )
                })
            })
            .map(|(n, scale)| {
                let material = if n % 2 == 0 { &material } else { &darker };
                part(meshes.add(Sphere::new(1.0)), material, scale)
            })
            .collect(),
        // Drawn by `stock_glass.rs`, above.
        Stock::Glass | Stock::Clay => Vec::new(),
        // Abrasive (jewellery plan PR 1): a low heap of grit a cell.
        Stock::Abrasive => cells
            .map(|at| {
                let heap = Transform::from_translation(at).with_scale(Vec3::new(
                    0.38 * cell,
                    0.14 * cell,
                    0.38 * cell,
                ));
                part(meshes.add(Sphere::new(1.0)), &material, heap)
            })
            .collect(),
        // A skein a cell: a fat ring of thread.
        Stock::Thread => cells
            .map(|at| {
                let skein = Torus::new(0.16 * cell, 0.36 * cell);
                part(
                    meshes.add(skein),
                    &material,
                    Transform::from_translation(at),
                )
            })
            .collect(),
        // A piece a row, the length of the piece, by its cut.
        Stock::Plank => plank::plank_parts(look, cell, (&material, &darker), meshes, materials),
        // A flat hide, its top edge rolled.
        Stock::Leather => {
            let hide = Cylinder::new(0.5, 0.04);
            let roll = Cylinder::new(0.09 * long * cell, 0.86 * wide * cell);
            vec![
                part(
                    meshes.add(hide),
                    &material,
                    Transform::from_scale(Vec3::new(0.94 * wide * cell, 1.0, 0.9 * long * cell)),
                ),
                part(
                    meshes.add(roll),
                    &material,
                    Transform::from_xyz(0.0, 0.06 * cell, -0.36 * long * cell)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ),
            ]
        }
        // Raw fibre (tailoring plan PR 1): a fluffy tuft a cell, a few
        // squashed balls; silk cocoons as small ovals.
        Stock::Fibre => cells
            .flat_map(|at| {
                let cocoons = look.material == Material::Silk;
                let puffs: [(Vec3, f32); 3] = match cocoons {
                    true => [
                        (Vec3::new(-0.2, 0.0, -0.15), 0.12),
                        (Vec3::new(0.2, 0.0, -0.05), 0.12),
                        (Vec3::new(0.0, 0.0, 0.2), 0.12),
                    ],
                    false => [
                        (Vec3::new(-0.15, 0.0, -0.1), 0.3),
                        (Vec3::new(0.18, 0.02, 0.0), 0.28),
                        (Vec3::new(-0.02, 0.08, 0.18), 0.26),
                    ],
                };
                let stretch = if cocoons { 1.7 } else { 1.0 };
                puffs.map(|(place, size)| {
                    let scale = Vec3::new(size * stretch, size * 0.55, size) * cell;
                    part(
                        meshes.add(Sphere::new(1.0)),
                        &material,
                        Transform::from_translation(at + place * cell).with_scale(scale),
                    )
                })
            })
            .collect(),
        // A bolt folded in three, each fold a little in from the last, the
        // middle one of patterned cloth in its second colour.
        Stock::Cloth => (0..3)
            .map(|fold| {
                let fold = fold as f32;
                let size = Vec3::new(
                    (0.9 - 0.05 * fold) * wide * cell,
                    0.08 * cell,
                    (0.8 - 0.06 * fold) * long * cell,
                );
                let colour = if fold == 1.0 { &darker } else { &material };
                part(
                    meshes.add(Cuboid::from_size(size)),
                    colour,
                    Transform::from_xyz(0.02 * fold * cell, 0.08 * fold * cell, 0.0),
                )
            })
            .collect(),
    }
}

/// What it looks like: metals shine, the rest are matte.
fn material_of(material: Material) -> StandardMaterial {
    if material.category() == Category::Metal {
        return super::ring::metal_material(material, None);
    }
    let base_color = match material.wood() {
        Some(wood) => {
            let [red, green, blue] = wood.heartwood;
            Color::srgb_u8(red, green, blue)
        }
        None => super::armour::colour_of(material),
    };
    StandardMaterial {
        base_color,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        ..default()
    }
}
