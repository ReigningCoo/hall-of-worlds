//! Remembered bags out in the open by night: as dark as the remembered ground
//! round them, or they would outshine what is in sight.

use bevy::prelude::*;

use super::{BagAssets, BagPart, MemoryPair, OfBag};
use crate::common::CurrentDungeon;
use crate::dungeon_map::{MemoryLight, sky_over};

/// Gives each remembered bag the material for where it lies, when bags are new
/// or more of the level is known.
pub(super) fn remember_outside(
    assets: Res<BagAssets>,
    dungeon: Res<CurrentDungeon>,
    mut parts: Query<(Ref<BagPart>, &OfBag, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (part, of_bag, mut material) in &mut parts {
        if !matches!(*part, BagPart::Remembered) || !(part.is_added() || dungeon.is_changed()) {
            continue;
        }
        let pairs = [&assets.remembered, &assets.cask_remembered];
        let own =
            (pairs.into_iter()).find(|pair| [&pair.inside, &pair.outside].contains(&&material.0));
        let Some(pair) = own else {
            continue;
        };
        let wanted = match sky_over(&dungeon, &[of_bag.0.cell()]) {
            true => &pair.outside,
            false => &pair.inside,
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}

/// Keeps those out in the open as dark as the sky leaves remembered ground.
pub(super) fn darken_outside(
    light: Res<MemoryLight>,
    assets: Res<BagAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !light.is_changed() {
        return;
    }
    for pair in [&assets.remembered, &assets.cask_remembered] {
        darken(pair, light.0, &mut materials);
    }
}

fn darken(pair: &MemoryPair, by: f32, materials: &mut Assets<StandardMaterial>) {
    if let Some(mut material) = materials.get_mut(&pair.outside) {
        material.base_color = Color::linear_rgb(by, by, by);
    }
}

#[cfg(test)]
mod tests;
