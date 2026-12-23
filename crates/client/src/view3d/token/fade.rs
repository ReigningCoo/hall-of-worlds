//! A void creature's body fading out (`common::Vanishing::fades`): its pieces
//! are told how much of them is left by their `MeshTag`, which the void skin's
//! shader thins them by, and the rest of the model (outline, x-ray, shadow)
//! goes first, as it can't be thinned.

use bevy::mesh::MeshTag;
use bevy::prelude::*;

use super::{ModelAnchor, ModelPart, TokenView};
use crate::common::Vanishing;

/// What `MeshTag` says of a piece all gone; one all there has none (0).
const ALL_GONE: f32 = 255.0;

/// The tag of a piece with `left` of it left, 1 to 0.
fn tag_of(left: f32) -> u32 {
    ((1.0 - left.clamp(0.0, 1.0)) * ALL_GONE).round() as u32
}

/// Thins each fading body's pieces, and hides what else is drawn of it.
pub fn fade_models(
    time: Res<Time>,
    fading: Query<&Vanishing>,
    views: Query<&TokenView>,
    anchors: Query<(&ChildOf, &Children), With<ModelAnchor>>,
    meshes: Query<Has<ModelPart>, With<Mesh3d>>,
    mut commands: Commands,
) {
    if fading.iter().all(|vanishing| !vanishing.fades) {
        return;
    }
    let now = time.elapsed_secs();
    for (child_of, children) in &anchors {
        let going = (views.get(child_of.parent()).ok())
            .and_then(|view| fading.get(view.owner).ok())
            .filter(|vanishing| vanishing.fades);
        let Some(vanishing) = going else {
            continue;
        };
        let tag = tag_of(vanishing.left(now).unwrap_or(0.0));
        for &child in children {
            match meshes.get(child) {
                Ok(true) => commands.entity(child).try_insert(MeshTag::new(tag)),
                Ok(false) => commands.entity(child).try_insert(Visibility::Hidden),
                Err(_) => continue,
            };
        }
    }
}

#[cfg(test)]
mod tests;
