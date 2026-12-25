//! The Remembered Places setting for what is drawn as models of its own (beds,
//! chests, barrels, hangings, benches' tools, casks and bottles, trees, fungi,
//! known traps): their sepia copies are hidden with Hide and darkened with Dim.
//! `update_meshes` and `daylight::tint_outside` do the same for the meshes.

use bevy::prelude::*;

use super::daylight::memory_dim;
use super::hide_unseen_tokens;
use super::sight_lines::SurfaceMaterial;
use super::trees::TreeMaterials;
use super::wind::SwayingTrees;
use crate::common::{GameView, Preferences, Remembered};

pub(super) struct RememberedModelsPlugin;

impl Plugin for RememberedModelsPlugin {
    fn build(&self, app: &mut App) {
        // After everything that draws them, so new ones never show for a frame.
        app.add_systems(
            Update,
            (dim_models, hide_models)
                .after(hide_unseen_tokens)
                .run_if(in_state(GameView::Dungeon)),
        );
    }
}

/// Darkens the sepia copies' colours with Dim. Their outlines are black.
fn dim_models(
    preferences: Res<Preferences>,
    still: Res<TreeMaterials>,
    swaying: Option<Res<SwayingTrees>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let dim = memory_dim(preferences.graphics.remembered);
    let wanted = Color::linear_rgb(dim, dim, dim);
    let swaying = swaying.as_ref().map(|trees| &trees.memory);
    for handle in [Some(&still.memory), swaying].into_iter().flatten() {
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
    let mut memory = vec![still.memory.id(), still.outline.id()];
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
