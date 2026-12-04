//! Wares drawn in what they are made of (glass and pottery plan PR 5): the
//! Retort, Alembic, Pelican, Cupel, smith's Crucible, Mortar and Pestle and
//! Bowl, their body in their skin's look (`skin.rs`), tipped as the other
//! tools are.

use bevy::prelude::*;
use shared::item::ItemKind;

use super::{Part, TIP, alembic, cupel, kitchen, mortar, pelican, retort, smithing};
use crate::item_art::skin::{Skin, skin_material};

/// A ware's parts (`Look::Ware`), against the picture's `VIEW_WIDTH` of 2.5.
pub(in crate::item_art) fn ware_parts(
    kind: ItemKind,
    skin: Skin,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let look = skin_material(skin);
    if smithing::is_smithing(kind) {
        return smithing::ware_picture_parts(kind, look, meshes, materials);
    }
    let body = materials.add(look);
    let body = Some(&body);
    let parts = match kind {
        ItemKind::Retort => retort::retort_parts(meshes, materials, body),
        ItemKind::Alembic => alembic::alembic_parts(meshes, materials, body),
        ItemKind::Pelican => pelican::pelican_parts(meshes, materials, body),
        ItemKind::Cupel => cupel::cupel_parts(meshes, materials, body),
        ItemKind::MortarAndPestle => mortar::mortar_parts(meshes, materials, body),
        _ => kitchen::bowl_parts(meshes, materials, body),
    };
    let tipped = Transform::from_rotation(Quat::from_rotation_x(TIP));
    parts
        .into_iter()
        .map(|part| Part {
            transform: tipped * part.transform,
            ..part
        })
        .collect()
}

#[cfg(test)]
#[path = "ware_tests.rs"]
mod tests;
