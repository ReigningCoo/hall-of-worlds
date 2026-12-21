//! Trees' own copies of the plants' materials with the wind's lean on
//! (`tree_sway.wesl`): their colours and outline in sight, their sepia copy
//! and its outline where remembered, and the red of a blow. Herbs, fruit,
//! fungi and stumps keep the plants' still ones. The colours follow the
//! plants' tint by the outside light.

use bevy::prelude::*;

use super::super::herbs::HerbMaterials;
use super::super::sight_lines::{SurfaceMaterial, load_tree_vertex};
use super::super::trees::TreeMaterials;

/// Swaying trees' materials.
#[derive(Resource)]
pub(in crate::dungeon_map) struct SwayingTrees {
    pub(in crate::dungeon_map) fill: Handle<SurfaceMaterial>,
    pub(in crate::dungeon_map) outline: Handle<SurfaceMaterial>,
    pub(in crate::dungeon_map) memory: Handle<SurfaceMaterial>,
    pub(in crate::dungeon_map) memory_outline: Handle<SurfaceMaterial>,
    pub(in crate::dungeon_map) flash: Handle<SurfaceMaterial>,
}

impl SwayingTrees {
    /// All of them, for the wind.
    pub(super) fn all(&self) -> [&Handle<SurfaceMaterial>; 5] {
        [
            &self.fill,
            &self.outline,
            &self.memory,
            &self.memory_outline,
            &self.flash,
        ]
    }
}

/// Makes them from the plants' and trees' still ones, once the scene's are.
pub(super) fn make_swaying_trees(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    (herbs, trees): (Res<HerbMaterials>, Res<TreeMaterials>),
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    load_tree_vertex(&asset_server);
    let mut swaying = |still: &Handle<SurfaceMaterial>| {
        let mut material = materials.get(still).cloned()?;
        material.extension.set_tree_sway();
        Some(materials.add(material))
    };
    let (Some(fill), Some(outline), Some(memory), Some(memory_outline), Some(flash)) = (
        swaying(&herbs.fill),
        swaying(&herbs.outline),
        swaying(&trees.memory),
        swaying(&trees.outline),
        swaying(&trees.flash),
    ) else {
        return;
    };
    commands.insert_resource(SwayingTrees {
        fill,
        outline,
        memory,
        memory_outline,
        flash,
    });
}

/// Keeps swaying trees' colours tinted as the plants' are.
pub(super) fn follow_tint(
    mut changed: MessageReader<AssetEvent<SurfaceMaterial>>,
    herbs: Res<HerbMaterials>,
    trees: Option<Res<SwayingTrees>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let tinted = changed.read().any(|event| match event {
        AssetEvent::Added { id } | AssetEvent::Modified { id } => *id == herbs.fill.id(),
        _ => false,
    });
    let Some(trees) = trees.filter(|_| tinted) else {
        return;
    };
    let Some(tint) = materials.get(&herbs.fill).map(|m| m.base.base_color) else {
        return;
    };
    if let Some(mut fill) = materials.get_mut(&trees.fill)
        && fill.base.base_color != tint
    {
        fill.base.base_color = tint;
    }
}
