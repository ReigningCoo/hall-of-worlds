//! Brewing's and Alchemy's tools (`shared::ability::Ability::tool`,
//! `shared::alchemy::Apparatus::item`): the cauldron, the mortar and pestle,
//! the retort, the alembic, the cupel, the filter, the pelican and the oil press; the tap casks are drawn from (`tap.rs`); the Whetstone (`whetstone.rs`); the lantern (`lantern.rs`); the kitchen tools (`kitchen.rs`); the woodworking, leatherworking, tailoring, jewellery, glassblowing and pottery tools (`woodwork.rs`, `leatherwork.rs`, `tailoring.rs`, `jewellery.rs`, `glass_pottery.rs`, built as weapons are, not tipped but for the Vat and the Glass Pot); and Smithing's tools (`smithing.rs`, built as weapons are, tipped by their own rule). Each is built standing upright (y up) and then
//! tipped towards the camera, so its picture shows it from the front and a
//! little above rather than from the top.

use bevy::prelude::*;
use shared::item::ItemKind;

use super::Part;

mod alembic;
mod cauldron;
mod cupel;
mod filter;
mod glass_pottery;
mod jewellery;
mod kitchen;
mod lantern;
mod leatherwork;
mod mortar;
mod oil_press;
mod pelican;
mod retort;
mod smithing;
mod tailoring;
mod tap;
mod ware;
mod whetstone;
mod woodwork;

pub(super) use ware::ware_parts;

/// How far a tool is tipped back about x, so its front faces the camera more.
const TIP: f32 = -0.7;

/// The parts of one of the tools (`Look::Tool`), against the picture's
/// `VIEW_WIDTH` of 2.5.
pub(super) fn tool_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    if woodwork::is_woodwork(kind) {
        return woodwork::picture_parts(kind, meshes, materials);
    }
    if smithing::is_smithing(kind) {
        return smithing::picture_parts(kind, meshes, materials);
    }
    if leatherwork::is_leatherwork(kind) {
        return leatherwork::picture_parts(kind, meshes, materials);
    }
    if tailoring::is_tailoring(kind) {
        return tailoring::picture_parts(kind, meshes, materials);
    }
    if jewellery::is_jewellery(kind) {
        return jewellery::picture_parts(kind, meshes, materials);
    }
    if glass_pottery::is_glass_pottery(kind) {
        return glass_pottery::picture_parts(kind, meshes, materials);
    }
    let parts = upright_parts(kind, meshes, materials);
    let tipped = Transform::from_rotation(Quat::from_rotation_x(TIP));
    parts
        .into_iter()
        .map(|part| Part {
            transform: tipped * part.transform,
            ..part
        })
        .collect()
}

/// A tool's parts standing upright, as it stands on a crafting bench.
fn upright_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    match kind {
        ItemKind::Cauldron => cauldron::cauldron_parts(meshes, materials),
        ItemKind::MortarAndPestle => mortar::mortar_parts(meshes, materials, None),
        ItemKind::Retort => retort::retort_parts(meshes, materials, None),
        ItemKind::Alembic => alembic::alembic_parts(meshes, materials, None),
        ItemKind::Cupel => cupel::cupel_parts(meshes, materials, None),
        ItemKind::Filter => filter::filter_parts(meshes, materials),
        ItemKind::Pelican => pelican::pelican_parts(meshes, materials, None),
        ItemKind::Tap => tap::tap_parts(meshes, materials),
        ItemKind::Whetstone => whetstone::whetstone_parts(meshes, materials),
        ItemKind::Lantern => lantern::lantern_parts(meshes, materials),
        ItemKind::Pan => kitchen::pan_parts(meshes, materials),
        ItemKind::Bowl => kitchen::bowl_parts(meshes, materials, None),
        ItemKind::Sieve => kitchen::sieve_parts(meshes, materials),
        kind if smithing::is_smithing(kind) => smithing::upright_parts(kind, meshes, materials),
        _ => oil_press::oil_press_parts(meshes, materials),
    }
}

/// One piece of a tool standing upright (`tool_pieces`): its mesh, where it
/// goes, and its colour (linear), for the maps' own models.
pub struct ToolPiece {
    pub mesh: Mesh,
    pub place: Transform,
    pub colour: Vec3,
}

/// A tool's pieces standing upright (woodworking, leatherworking, jewellery
/// and small tailoring tools lying flat, as on their benches), in the pictures' units
/// (about 2 across), for a model of it on the maps: a crafting bench's
/// tools (`dungeon_map`).
pub fn tool_pieces(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<ToolPiece> {
    let parts = if woodwork::lies_on_bench(kind) {
        woodwork::lying_parts(kind, meshes, materials)
    } else if leatherwork::is_leatherwork(kind) {
        leatherwork::lying_parts(kind, meshes, materials)
    } else if tailoring::is_tailoring(kind) {
        tailoring::bench_parts(kind, meshes, materials)
    } else if jewellery::is_jewellery(kind) {
        jewellery::bench_parts(kind, meshes, materials)
    } else if glass_pottery::is_glass_pottery(kind) {
        glass_pottery::bench_parts(kind, meshes, materials)
    } else {
        upright_parts(kind, meshes, materials)
    };
    let pieces = parts.iter().filter_map(|part| {
        let mesh = meshes.get(&part.mesh)?.clone();
        let colour = materials.get(&part.material)?.base_color.to_linear();
        Some(ToolPiece {
            mesh,
            place: part.transform,
            colour: Vec3::new(colour.red, colour.green, colour.blue),
        })
    });
    // The handles go with `parts`, and the assets with them.
    pieces.collect()
}

/// The cells a tool's picture fills, wide and long: its item's.
pub(super) fn cells(kind: ItemKind) -> (u8, u8) {
    let shape = kind.def().shape;
    (shape.width, shape.height)
}

/// A material with this colour and roughness, not metal.
fn matte(red: f32, green: f32, blue: f32, roughness: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(red, green, blue),
        perceptual_roughness: roughness,
        reflectance: 0.15,
        ..default()
    }
}

/// Dark iron, a little shiny.
fn iron(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.32),
        metallic: 0.7,
        perceptual_roughness: 0.55,
        ..default()
    })
}

#[cfg(test)]
mod tests;
