//! Tailoring's tools (tailoring plan PR 8): the Cards, Spindle, Band Loom,
//! Vat, Shears and Needle as items, built in millimetres with the weapons'
//! kit (`ranged::model`) and fitted to their cells in proportion, as the
//! leatherworking tools are. The Vat is built standing and its picture
//! tipped back to show the dye inside; the rest lie in the picture's plane.
//! On a Spinning Wheel or Tailor's Table the small ones lie flat and the
//! Vat stands (`bench_parts`). Beech, oak, copper, iron, steel, wool.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::armour::matte;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::{CLAY, look_of};

mod band_loom;
mod cards;
mod cutting;
mod spindle;
mod vat;

/// Every one of Tailoring's tools, drawn here.
#[cfg(test)]
pub(super) const TAILORING_TOOLS: [ItemKind; 6] = [
    ItemKind::Cards,
    ItemKind::Spindle,
    ItemKind::BandLoom,
    ItemKind::Vat,
    ItemKind::Shears,
    ItemKind::Needle,
];

/// Whether `kind` is one of Tailoring's tools.
pub(super) fn is_tailoring(kind: ItemKind) -> bool {
    kind.is_tailor_tool()
}

/// How far the Vat's picture is tipped back, to show the dye inside.
const TIP: f32 = 0.5;

/// The model of a tool of `kind` as built: the Vat standing (y up), the
/// rest lying in the picture's plane (x across, y up, z to the camera).
fn build(kind: ItemKind) -> Model {
    match kind {
        ItemKind::Cards => cards::cards(),
        ItemKind::Spindle => spindle::spindle(),
        ItemKind::BandLoom => band_loom::band_loom(),
        ItemKind::Vat => vat::vat(),
        ItemKind::Shears => cutting::shears(),
        _ => cutting::needle(),
    }
}

/// The model as its picture shows it: the Vat tipped back.
fn picture_model(kind: ItemKind) -> Model {
    let model = build(kind);
    if kind == ItemKind::Vat {
        return turned(model, Quat::from_rotation_x(TIP));
    }
    model
}

/// `model` turned by `turn`.
pub(super) fn turned(mut model: Model, turn: Quat) -> Model {
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

/// What each stuff is drawn in for a tool of `kind`.
fn material(kind: ItemKind, stuff: Stuff) -> StandardMaterial {
    let wool = matte(Color::srgb(0.86, 0.81, 0.7), 0.95);
    match (kind, stuff) {
        (ItemKind::Vat, Stuff::Main) => StandardMaterial {
            base_color: Color::srgb(0.66, 0.38, 0.22),
            metallic: 0.35,
            perceptual_roughness: 0.5,
            ..default()
        },
        (ItemKind::Shears | ItemKind::Needle, Stuff::Main) => super::woodwork::steel(true),
        (ItemKind::Needle, Stuff::Metal) => look_of(Material::Brass, None),
        (_, Stuff::Metal) => super::woodwork::steel(false),
        (_, Stuff::Main) => look_of(Material::Beech, None),
        (ItemKind::Spindle, Stuff::Second) => matte(CLAY, 0.85),
        (_, Stuff::Second) => look_of(Material::Oak, None),
        (_, Stuff::String) | (_, Stuff::Feather) => wool,
        // The dye in the Vat, indigo.
        (ItemKind::Vat, Stuff::Leather) => StandardMaterial {
            base_color: Color::srgb(0.12, 0.17, 0.42),
            perceptual_roughness: 0.2,
            reflectance: 0.4,
            ..default()
        },
        // The band on the loom, madder red.
        (ItemKind::BandLoom, Stuff::Leather) => matte(Color::srgb(0.62, 0.16, 0.12), 0.9),
        (_, Stuff::Leather) => matte(Color::srgb(0.36, 0.24, 0.15), 0.8),
        (_, Stuff::Dark) => matte(Color::srgb(0.16, 0.1, 0.08), 0.45),
        (_, Stuff::Light) => matte(Color::srgb(0.88, 0.84, 0.72), 0.55),
    }
}

/// A tool's picture (`Look::Tool`), facing the pictures' camera.
pub(super) fn picture_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = picture_model(kind);
    let paint = |stuff| material(kind, stuff);
    let cells = super::cells(kind);
    crate::item_art::ranged::parts(&model, cells, Fit::Even, paint, meshes, materials)
}

/// A tool as a bench shows it (`tool_pieces`), in the pictures' units: the
/// Vat standing as built, the rest lying flat, face up.
pub(super) fn bench_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let paint = |stuff| material(kind, stuff);
    let cells = super::cells(kind);
    let model = build(kind);
    let parts = crate::item_art::ranged::parts(&model, cells, Fit::Even, paint, meshes, materials);
    let place = if kind == ItemKind::Vat {
        Transform::IDENTITY
    } else {
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
    };
    parts
        .into_iter()
        .map(|part| Part {
            transform: place,
            ..part
        })
        .collect()
}

#[cfg(test)]
mod tests;
