//! Smithing's tools (smithing plan PR 10): the Anvil and Small Anvil, the
//! Slack Tub and Grindstone, Tongs, Swage Block, Stakes, Draw Plate, Mail
//! Pliers, Files, Vise, the smith's Crucible and Moulds, built in
//! millimetres with the weapons' kit (`ranged::model`), standing upright (y
//! up, z to the front), and fitted to their cells as weapons are. Pictures
//! tip the bulky ones back a little to show their tops; a Forge shows its
//! Anvil, Slack Tub and Grindstone standing (`upright_parts`). Dull iron,
//! brighter steel faces, oak, sandstone and clay.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

mod anvils;
mod founding;
mod hand;
mod shop;
mod tub;

/// Every one of Smithing's tools, drawn here.
pub(super) const SMITHING_TOOLS: [ItemKind; 13] = [
    ItemKind::Anvil,
    ItemKind::SmallAnvil,
    ItemKind::SlackTub,
    ItemKind::Grindstone,
    ItemKind::Tongs,
    ItemKind::SwageBlock,
    ItemKind::Stakes,
    ItemKind::DrawPlate,
    ItemKind::MailPliers,
    ItemKind::Files,
    ItemKind::Vise,
    ItemKind::SmithsCrucible,
    ItemKind::Moulds,
];

/// Whether `kind` is one of Smithing's tools.
pub(super) fn is_smithing(kind: ItemKind) -> bool {
    SMITHING_TOOLS.contains(&kind)
}

/// How far a bulky tool's picture is tipped back, to show its top.
const TIP: f32 = 0.45;

/// The model of a tool of `kind` standing upright, in millimetres.
fn build(kind: ItemKind) -> Model {
    let mut model = Model::default();
    match kind {
        ItemKind::Anvil => anvils::anvil(&mut model),
        ItemKind::SmallAnvil => anvils::small_anvil(&mut model),
        ItemKind::SlackTub => tub::slack_tub(&mut model),
        ItemKind::Grindstone => tub::grindstone(&mut model),
        ItemKind::Tongs => hand::tongs(&mut model),
        ItemKind::SwageBlock => shop::swage_block(&mut model),
        ItemKind::Stakes => shop::stakes(&mut model),
        ItemKind::DrawPlate => hand::draw_plate(&mut model),
        ItemKind::MailPliers => hand::mail_pliers(&mut model),
        ItemKind::Files => hand::files(&mut model),
        ItemKind::Vise => shop::vise(&mut model),
        ItemKind::SmithsCrucible => founding::crucible(&mut model),
        _ => founding::moulds(&mut model),
    }
    model
}

/// Whether its picture is tipped back: everything but the flat hand tools.
fn tipped(kind: ItemKind) -> bool {
    !matches!(
        kind,
        ItemKind::Tongs | ItemKind::DrawPlate | ItemKind::MailPliers | ItemKind::Files
    )
}

/// The model as its picture shows it.
fn picture_model(kind: ItemKind) -> Model {
    let mut model = build(kind);
    if tipped(kind) {
        let turn = Quat::from_rotation_x(TIP);
        for triangles in &mut model.triangles {
            for triangle in triangles.iter_mut() {
                *triangle = triangle.map(|corner| turn * corner);
            }
        }
    }
    model
}

/// What each stuff is drawn in: iron the main body, steel faces and jaws,
/// oak, sandstone (`Light`), and clay for the crucible or water for the
/// tub (`Leather`).
fn material(kind: ItemKind, stuff: Stuff) -> StandardMaterial {
    let flat = |red: f32, green: f32, blue: f32, roughness: f32| StandardMaterial {
        base_color: Color::srgb(red, green, blue),
        perceptual_roughness: roughness,
        reflectance: 0.2,
        ..default()
    };
    // Flat polished metal faces the pictures' light and would draw white.
    let metal = |grey: f32| StandardMaterial {
        base_color: Color::srgb(grey, grey + 0.01, grey + 0.03),
        metallic: 0.25,
        perceptual_roughness: 0.6,
        ..default()
    };
    match stuff {
        Stuff::Main => metal(0.3),
        Stuff::Metal => metal(0.55),
        Stuff::Light => flat(0.74, 0.64, 0.48, 0.95),
        Stuff::Leather if kind == ItemKind::SlackTub => StandardMaterial {
            base_color: Color::srgb(0.22, 0.34, 0.42),
            perceptual_roughness: 0.15,
            reflectance: 0.5,
            ..default()
        },
        Stuff::Leather => flat(0.76, 0.7, 0.6, 0.9),
        other => Palette::new(Material::Iron, Material::Oak, Material::Hemp).material(other),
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

/// A ware of Smithing's (the Crucible) in its picture, its body (built as
/// leather) drawn in `body` instead (glass and pottery plan PR 5).
pub(super) fn ware_picture_parts(
    kind: ItemKind,
    body: StandardMaterial,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = picture_model(kind);
    let paint = |stuff| match stuff {
        Stuff::Leather => body.clone(),
        other => material(kind, other),
    };
    let cells = super::cells(kind);
    crate::item_art::ranged::parts(&model, cells, Fit::Even, paint, meshes, materials)
}

/// A tool standing upright, untipped, in the pictures' units: how a Forge
/// shows its Anvil, Slack Tub and Grindstone (`tool_pieces`).
pub(super) fn upright_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(kind);
    let paint = |stuff| material(kind, stuff);
    let parts = crate::item_art::ranged::parts(
        &model,
        super::cells(kind),
        Fit::Even,
        paint,
        meshes,
        materials,
    );
    // Standing as built rather than facing the pictures' camera.
    parts
        .into_iter()
        .map(|part| Part {
            transform: Transform::IDENTITY,
            ..part
        })
        .collect()
}

#[cfg(test)]
mod tests;
