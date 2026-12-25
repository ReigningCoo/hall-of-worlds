//! Wooden furniture carried as items (woodwork plan PR 6,
//! `shared::furniture::FurnitureForm`): a simple model of each design built
//! in millimetres with the weapons' kit (`ranged::model`), a cell taken as a
//! metre, seen from the front and above, fitted to its cells in proportion.
//! The wood its own (heartwood colour), iron fittings, linen and candle wax
//! pale. Placed pieces are `dungeon_map`'s own models; these are only
//! pictures.

use bevy::prelude::*;
use shared::furniture::{Furniture, FurnitureForm};
use shared::material::Material;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

mod seats;
mod storage;
mod tables;

/// A cell, in millimetres.
const CELL: f32 = 1000.0;
/// How far it is tipped towards the camera, so its top shows.
const TIP: f32 = 0.55;

/// The model of a form: x along its length, y up, z out of its front.
fn build(form: &FurnitureForm) -> Model {
    let (long, short) = form.size;
    let (length, depth) = (f32::from(long) * CELL, f32::from(short) * CELL);
    let mut model = Model::default();
    match form.furniture {
        Furniture::Table { style } => tables::table(&mut model, style, length, depth),
        Furniture::GamesTable { .. } => tables::games_table(&mut model, length, depth),
        Furniture::CraftingBench { .. } => tables::crafting_bench(&mut model, length, depth),
        Furniture::BarCounter { counter } => tables::bar_counter(&mut model, counter, length),
        Furniture::Chair { style, arms } => seats::chair(&mut model, style, arms),
        Furniture::Bench { style } => seats::bench(&mut model, style, length),
        Furniture::Bed { bed } if bed.is_for_pets() => storage::basket(&mut model),
        Furniture::Bed { .. } => storage::bed(&mut model, length, depth),
        Furniture::Chest { .. } => storage::chest(&mut model, length),
        Furniture::Wardrobe { .. } => storage::wardrobe(&mut model, length),
        Furniture::Crates { crates } => storage::crates(&mut model, crates.count()),
        Furniture::Barrel { barrel } => storage::barrel(&mut model, barrel),
        Furniture::Candles { candles } => storage::candles(&mut model, candles.candles()),
        Furniture::CaskRack { .. } => storage::cask_rack(&mut model, length),
        Furniture::BottleRack { rack } => storage::bottle_rack(&mut model, rack, length),
        // Not carried: stone and cloth.
        Furniture::Fireplace { .. } | Furniture::Sacks { .. } | Furniture::Astrolabe => {
            model.block(Stuff::Main, Vec3::ZERO, Vec3::splat(CELL / 2.0));
        }
    }
    tipped(model)
}

/// The model tipped about x towards the camera.
fn tipped(mut model: Model) -> Model {
    let turn = Quat::from_rotation_x(TIP);
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

/// A furniture item's picture (`Look::Furniture`), in its own wood.
pub(super) fn furniture_parts(
    form: &FurnitureForm,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(form);
    let palette = Palette::new(form.wood, form.wood, Material::Linen);
    let material = |stuff| match stuff {
        // Wax and linen pale; the rest as weapons' stuffs.
        Stuff::String => palette.material(Stuff::Light),
        other => palette.material(other),
    };
    crate::item_art::ranged::parts(&model, cells(form), Fit::Even, material, meshes, materials)
}

/// The cells its picture fills: its item's.
pub(super) fn cells(form: &FurnitureForm) -> (u8, u8) {
    let shape = form.shape();
    (shape.width, shape.height)
}

#[cfg(test)]
mod tests;
