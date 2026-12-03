//! Woodworking tools (woodwork plan PR 5): the Saw, Froe, Drawknife and
//! Chisel as items, built in millimetres with the weapons' kit
//! (`ranged::model`) and fitted to their cells as weapons are; and, only for
//! a Workbench on the maps, a plain hatchet and a carpenter's mallet for the
//! Axe and Mallet places (their items are drawn as blades and blunt weapons).
//! Steel blades, beech handles, iron fittings.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

mod bench;
mod chisel;
mod drawknife;
mod froe;
mod saw;

/// Whether `kind` is drawn here as a picture: the four woodworking tools.
pub(super) fn is_woodwork(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Saw | ItemKind::Froe | ItemKind::Drawknife | ItemKind::Chisel
    )
}

/// Whether `kind` has a model lying on a Workbench: the four, a hatchet for
/// the Axe and a mallet for the Mallet (a Hammer by kind).
pub(super) fn lies_on_bench(kind: ItemKind) -> bool {
    is_woodwork(kind) || matches!(kind, ItemKind::Axe | ItemKind::Hammer)
}

/// The model of a tool of `kind` in millimetres (the picture's plane x
/// across and y up, z towards the camera), how it is fitted, and its cells.
fn build(kind: ItemKind) -> (Model, Fit, (u8, u8)) {
    let cells = super::cells(kind);
    match kind {
        ItemKind::Saw => (saw::saw(), Fit::Long, cells),
        ItemKind::Froe => (froe::froe(), Fit::Even, cells),
        ItemKind::Drawknife => (drawknife::drawknife(), Fit::Even, cells),
        ItemKind::Chisel => (chisel::chisel(), Fit::Even, cells),
        ItemKind::Axe => (bench::hatchet(), Fit::Even, (1, 2)),
        _ => (bench::mallet(), Fit::Even, (1, 2)),
    }
}

/// What the wood is drawn in: beech handles.
fn palette() -> Palette {
    Palette::new(Material::Steel, Material::Beech, Material::Hemp)
}

/// Blades a dull steel and fittings darker iron: flat polished metal
/// faces the pictures' light and would draw white.
pub(super) fn steel(blade: bool) -> StandardMaterial {
    let grey = if blade { 0.58 } else { 0.34 };
    StandardMaterial {
        base_color: Color::srgb(grey, grey + 0.01, grey + 0.04),
        metallic: 0.25,
        perceptual_roughness: 0.55,
        ..default()
    }
}

/// A tool's picture (`Look::Tool`), facing the pictures' camera.
pub(super) fn picture_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit, cells) = build(kind);
    let palette = palette();
    let material = |stuff| match stuff {
        Stuff::Main | Stuff::Metal => steel(stuff == Stuff::Main),
        other => palette.material(other),
    };
    crate::item_art::ranged::parts(&model, cells, fit, material, meshes, materials)
}

/// A tool lying flat, its face up and its length along -z, in the
/// pictures' units: how a Workbench shows it (`tool_pieces`).
pub(super) fn lying_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let flat = Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
    let parts = picture_parts(kind, meshes, materials);
    parts
        .into_iter()
        .map(|part| Part {
            transform: flat,
            ..part
        })
        .collect()
}

/// The same model turned about z (towards the camera) by `angle`, so a
/// straight tool lies across its square picture.
pub(super) fn turned(mut model: Model, angle: f32) -> Model {
    let turn = Quat::from_rotation_z(angle);
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

#[cfg(test)]
mod tests;
