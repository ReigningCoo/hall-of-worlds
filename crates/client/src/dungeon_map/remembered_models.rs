//! The Remembered Places setting for what is drawn as models of its own (beds,
//! chests, barrels, hangings, benches' tools, casks and bottles, trees, fungi,
//! known traps): their sepia copies are hidden with Hide and darkened with Dim.
//! Those out in the open go by the sky's light too, as remembered ground does,
//! or they would outshine what is in sight at night.
//! `update_meshes` and `daylight::tint_outside` do the same for the meshes.

use bevy::prelude::*;

use super::daylight::{OutsideLight, memory_dim};
use super::hide_unseen_tokens;
use super::sight_lines::SurfaceMaterial;
use super::trees::TreeMaterials;
use super::wind::SwayingTrees;
use crate::common::{GameView, Lightning, Preferences, Remembered};

/// How much of its colour something remembered out in the open is drawn with,
/// from 0 to 1, by the sky's light (`ground`'s bags are not drawn here).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct MemoryLight(pub f32);

impl Default for MemoryLight {
    fn default() -> Self {
        Self(1.0)
    }
}

pub(super) struct RememberedModelsPlugin;

impl Plugin for RememberedModelsPlugin {
    fn build(&self, app: &mut App) {
        // After everything that draws them, so new ones never show for a frame.
        app.init_resource::<MemoryLight>().add_systems(
            Update,
            (light_memory, dim_models, hide_models)
                .chain()
                .after(hide_unseen_tokens)
                .run_if(in_state(GameView::Dungeon)),
        );
    }
}

/// Keeps `MemoryLight` as remembered ground's (`daylight::tint_outside`).
fn light_memory(
    (outside, lightning): (Res<OutsideLight>, Res<Lightning>),
    mut light: ResMut<MemoryLight>,
) {
    let lit = outside.lit_in(lightning.0).max_element();
    light.set_if_neq(MemoryLight(lit));
}

/// Darkens the sepia copies' colours with Dim, and those out in the open by the
/// sky's light. Their outlines are black.
fn dim_models(
    (preferences, light): (Res<Preferences>, Res<MemoryLight>),
    still: Res<TreeMaterials>,
    swaying: Option<Res<SwayingTrees>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let dim = memory_dim(preferences.graphics.remembered);
    let outside = dim * light.0;
    let swaying = swaying.as_ref().map(|trees| (&trees.memory, outside));
    let still = [(&still.memory, dim), (&still.memory_outside, outside)];
    for (handle, by) in still.into_iter().chain(swaying) {
        let wanted = Color::linear_rgb(by, by, by);
        let stale = (materials.get(handle)).is_some_and(|m| m.base.base_color != wanted);
        if stale && let Some(mut material) = materials.get_mut(handle) {
            material.base.base_color = wanted;
        }
    }
}

/// Hides the sepia copies and their outlines with Hide: all of them when the
/// setting changes, and each as it is spawned.
fn hide_models(
    preferences: Res<Preferences>,
    still: Res<TreeMaterials>,
    swaying: Option<Res<SwayingTrees>>,
    mut copies: Query<(Ref<MeshMaterial3d<SurfaceMaterial>>, &mut Visibility)>,
    mut hidden: Local<bool>,
) {
    let hide = preferences.graphics.remembered == Remembered::Hide;
    let changed = *hidden != hide;
    *hidden = hide;
    if !hide && !changed {
        return;
    }
    let wanted = match hide {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    };
    let mut memory = vec![
        still.memory.id(),
        still.memory_outside.id(),
        still.outline.id(),
    ];
    if let Some(trees) = &swaying {
        memory.extend([trees.memory.id(), trees.memory_outline.id()]);
    }
    for (material, mut visibility) in &mut copies {
        if (changed || material.is_added()) && memory.contains(&material.0.id()) {
            visibility.set_if_neq(wanted);
        }
    }
}

#[cfg(test)]
mod tests;
