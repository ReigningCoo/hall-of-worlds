//! Leatherworking tools (leatherwork plan PR 6): the Round Knife, Awl, Last
//! and Stamps as items, built in millimetres with the weapons' kit
//! (`ranged::model`) and fitted to their cells as weapons are, as the
//! woodworking tools are; lying flat on a Leatherworker's Bench. Steel
//! blades, beech handles and last, iron fittings.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

mod awl;
mod last;
mod round_knife;
mod stamps;

/// Whether `kind` is drawn here: the four leatherworking tools.
pub(super) fn is_leatherwork(kind: ItemKind) -> bool {
    kind.is_leather_tool()
}

/// The model of a tool of `kind` in millimetres (the picture's plane x
/// across and y up, z towards the camera), how it is fitted, and its cells.
fn build(kind: ItemKind) -> (Model, Fit, (u8, u8)) {
    let cells = super::cells(kind);
    match kind {
        ItemKind::RoundKnife => (round_knife::round_knife(), Fit::Even, cells),
        ItemKind::Awl => (awl::awl(), Fit::Even, cells),
        ItemKind::Last => (last::last(), Fit::Even, cells),
        _ => (stamps::stamps(), Fit::Even, cells),
    }
}

/// A tool's picture (`Look::Tool`), facing the pictures' camera: steel
/// blades, beech wood, iron fittings, a brown leather roll.
pub(super) fn picture_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit, cells) = build(kind);
    let palette = Palette::new(Material::Steel, Material::Beech, Material::Hemp);
    let material = |stuff| match stuff {
        Stuff::Main | Stuff::Metal => super::woodwork::steel(stuff == Stuff::Main),
        other => palette.material(other),
    };
    crate::item_art::ranged::parts(&model, cells, fit, material, meshes, materials)
}

/// A tool lying flat, its face up and its length along -z, in the
/// pictures' units: how a Leatherworker's Bench shows it (`tool_pieces`).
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

#[cfg(test)]
mod tests;
