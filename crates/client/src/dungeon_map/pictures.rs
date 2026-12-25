//! The wall and floor textures for the place, and its memory's look.

use bevy::prelude::*;
use shared::hall;
use shared::protocol::LevelKind;

use super::dress::{dress, site_seed};
use super::dressed::Dressed;
use super::mesh::Surface;
use super::other_floors::has_floors_below;
use super::sight_lines::{MaskSide, SurfaceMaterial};
use super::textures::MipQueue;
use super::theme::dress_level;
use super::{MEMORY_ALPHA, SurfaceMaterials};
use crate::common::{CurrentDungeon, WorldReturn};

/// The wall and floor textures for the place the player is in: its kind's,
/// picked by where it is.
pub(super) fn apply_theme(
    dungeon: Res<CurrentDungeon>,
    place: Res<WorldReturn>,
    asset_server: Res<AssetServer>,
    surfaces: Res<SurfaceMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut queue: ResMut<MipQueue>,
    mut dressed: ResMut<Dressed>,
) {
    if !dungeon.is_changed() && !dressed.is_changed() {
        return;
    }
    let kind = dungeon.info.as_ref().map(|info| info.kind);
    let dressing = dressed.chosen(dress_level(dungeon.info.as_ref(), site_seed(kind, place.0)));
    dressed.bypass_change_detection().now = Some(dressing);
    dress(
        &surfaces,
        &mut materials,
        dressing,
        false,
        &asset_server,
        &mut queue,
    );
    let floor = Surface::Floor.index();
    if let Some(mut material) = materials.get_mut(&surfaces.solid[floor]) {
        material.base.base_color = floor_tint(kind);
    }
    // Nothing in the Hall of Worlds is drawn see-through (owner): memory there
    // is solid, like a town's. Nor on a floor with floors drawn below it
    // (owner): they would show through what is remembered.
    let in_hall = matches!(kind, Some(LevelKind::Hall { .. }));
    let solid = in_hall || has_floors_below(dungeon.info.as_ref());
    for (surface, handle) in Surface::ALL.iter().zip(&surfaces.memory) {
        if let Some(mut material) = materials.get_mut(handle) {
            let (alpha, mode) = memory_look(*surface, solid);
            if material.base.alpha_mode != mode || material.base.base_color.alpha() != alpha {
                material.base.alpha_mode = mode;
                material.base.base_color.set_alpha(alpha);
            }
        }
    }
    // Nothing blocks sight in the Hall, so the mask, which only reaches the
    // floor the camera shows, isn't used there: it would cut off the far end.
    let sides = [
        (&surfaces.solid, MaskSide::InSight),
        (&surfaces.stairs_through, MaskSide::InSight),
        (&surfaces.memory, MaskSide::OutOfSight),
    ];
    for (handles, side) in sides {
        for handle in handles {
            if let Some(mut material) = materials.get_mut(handle) {
                material.extension.set_side((!in_hall).then_some(side));
            }
        }
    }
}

/// A surface's opacity when remembered, and how it is drawn: half see-through,
/// or solid everywhere if `solid`. A town's surfaces and furniture are always
/// solid: a whole town is remembered at once, and blended meshes wouldn't sort
/// (nor would a table's legs under its top).
pub(super) fn memory_look(surface: Surface, solid: bool) -> (f32, AlphaMode) {
    if surface == Surface::TownBlend {
        // Fading by its corners' own opacity, solid or not.
        (1.0, AlphaMode::Blend)
    } else if solid || surface.is_town() || surface == Surface::Furniture {
        (1.0, AlphaMode::Opaque)
    } else {
        (MEMORY_ALPHA, AlphaMode::Blend)
    }
}

/// The Hall of Worlds' marble takes a little of the Hall's hue where the player
/// is (`shared::hall::hue`); any other floor is as drawn.
fn floor_tint(kind: Option<LevelKind>) -> Color {
    match kind {
        Some(LevelKind::Hall { origin }) => Color::hsl(hall::hue(origin) as f32, 0.3, 0.95),
        _ => Color::WHITE,
    }
}

#[cfg(test)]
mod tests;
