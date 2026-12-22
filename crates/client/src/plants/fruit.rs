//! Fruit plants' models (fruit plan PR 4): one builder per plant family, from
//! each fruit's `FruitPlantLook` (its height, spread, leaf and flower colours
//! and sizes, and where its fruit hangs), at each stage: small while young,
//! leafy, flowering, then fruiting in the fruit's unripe and ripe colours.
//! Several variants each, from their own random numbers, which a plant keeps
//! from stage to stage. Black outlines as every model has. Built once.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::fruit::{FruitDef, FruitStage, PlantFamily};
use shared::rng::{Rng, Seed};

use super::models::{PlantMeshes, VARIANTS};
use super::pieces::Pieces;
use super::plan::{METRE, between};

mod cactus;
mod conifer;
mod dress;
mod giant;
mod look;
mod low;
mod palm;
mod rosette;
mod shrub;
mod tree;
mod vine;

use dress::Dress;
use look::{Look, Show, drawn_metres};

/// For the plants' own random numbers: the same everywhere, so every client
/// draws a plant alike.
const LOOKS: Seed = Seed::new(0x6672_7569_7473);

/// Fruit plant models built so far, by fruit, stage and variant.
#[derive(Resource, Default)]
pub struct FruitModels {
    built: HashMap<(String, FruitStage, u8), PlantMeshes>,
}

impl FruitModels {
    /// Variant `variant` of `def`'s plant at `stage`, built if it hasn't been.
    pub fn get(
        &mut self,
        def: &FruitDef,
        stage: FruitStage,
        variant: u8,
        meshes: &mut Assets<Mesh>,
    ) -> PlantMeshes {
        let variant = variant % VARIANTS;
        self.built
            .entry((def.key.clone(), stage, variant))
            .or_insert_with(|| {
                let pieces = build(def, stage, variant);
                PlantMeshes {
                    fill: meshes.add(pieces.fill.into_mesh()),
                    outline: meshes.add(pieces.outline.into_mesh()),
                }
            })
            .clone()
    }
}

/// How tall `def`'s plant is drawn grown, and how far it reaches from its
/// middle, in world units: what a click on it may land on.
pub fn fruit_plant_size(def: &FruitDef) -> (f32, f32) {
    let (height, width) = drawn_metres(def);
    (height * METRE * 1.15, width / 2.0 * METRE * 1.1)
}

/// The radius of `def`'s trunk grown, in world units.
pub(super) fn fruit_trunk(def: &FruitDef) -> f32 {
    (fruit_plant_size(def).0 / 1.15 * 0.045).clamp(0.3, 1.6)
}

/// `def`'s trunk's radius and its crown's reach, `size` as big as grown.
pub(super) fn sized_spread(def: &FruitDef, size: f32) -> (f32, f32) {
    (
        fruit_trunk(def) * size.max(0.3),
        fruit_plant_size(def).1 * size,
    )
}

/// `sized_spread` of a plant with a trunk at `stage`; `None` for any other.
pub fn fruit_spread(def: &FruitDef, stage: FruitStage) -> Option<(f32, f32)> {
    let size = if stage == FruitStage::Young {
        look::YOUNG
    } else {
        1.0
    };
    def.plant.has_trunk().then(|| sized_spread(def, size))
}

/// Builds variant `variant` of `def`'s plant at `stage`, standing on the
/// origin.
fn build(def: &FruitDef, stage: FruitStage, variant: u8) -> Pieces {
    build_sized(def, stage, variant, None)
}

/// `build`, `size` as big as grown if given (a felled tree growing back,
/// `plants::tree`), else as big as `stage` is.
pub(super) fn build_sized(
    def: &FruitDef,
    stage: FruitStage,
    variant: u8,
    size: Option<f32>,
) -> Pieces {
    let seed = LOOKS.derive(&def.key);
    let mut rng = Seed::new(seed.at(&[i64::from(variant % VARIANTS)])).rng();
    let look = Look::new(def, stage, size, &mut rng);
    let mut dress = Dress {
        look: &look,
        rng: Seed::new(seed.derive("dress").at(&[i64::from(variant)])).rng(),
        sits: false,
    };
    let build = match def.plant {
        PlantFamily::BroadleafTree => tree::tree,
        PlantFamily::Conifer => conifer::conifer,
        PlantFamily::Palm => palm::palm,
        PlantFamily::Shrub => shrub::shrub,
        PlantFamily::Canes => shrub::canes,
        PlantFamily::Vine => vine::vine,
        PlantFamily::GroundVine => vine::ground_vine,
        PlantFamily::LowMat => low::mat,
        PlantFamily::LowHerb => low::herb,
        PlantFamily::GiantHerb => giant::giant,
        PlantFamily::Rosette => rosette::rosette,
        PlantFamily::PadCactus => cactus::pads,
        PlantFamily::ColumnCactus => cactus::column,
    };
    let mut pieces = Pieces::default();
    build(&mut pieces, &look, &mut rng, &mut dress);
    pieces
}

/// The `i`th of `n` ways round, a little off even.
fn around(i: usize, n: usize, rng: &mut Rng) -> f32 {
    (i as f32 + between(rng, -0.3, 0.3)) / n as f32 * TAU
}

/// Outwards `angle` round, rising `rise` for each unit out.
fn out(angle: f32, rise: f32) -> Vec3 {
    Vec3::new(angle.cos(), rise, angle.sin())
}

#[cfg(test)]
mod fruit_tests;
