//! Keeping documents that stand on their own over the game (the minimap, the
//! action bar, the buttons in the corners) inside the safe area.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::safe_area::pushed_in;
use super::{SafeArea, WholeWindow};
use crate::dom::Document;

/// A document's own place, as its owner gave it, before the safe area moved it
/// in: left, top, right, bottom.
#[derive(Component, Clone, Copy)]
pub(super) struct Unfitted([Val; 4]);

/// Moves every document that is a root of its own, placed by its edges
/// (absolute), in from the edges by the safe area, keeping where its owner
/// put it to move it again when the safe area or the interface's size
/// changes. Moving panels and dialogs are the widgets' and stay where they
/// are put, as does a document of the `WholeWindow`.
#[allow(clippy::type_complexity)]
pub(super) fn fit_documents(
    mut commands: Commands,
    area: Res<SafeArea>,
    ui_scale: Res<UiScale>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut roots: Query<
        (Entity, &mut Node, Option<&Unfitted>),
        (With<Document>, Without<ChildOf>, Without<WholeWindow>),
    >,
) {
    let Some(window) = window else {
        return;
    };
    let inset = area.in_ui_pixels(window.resolution.scale_factor(), ui_scale.0);
    for (entity, mut node, unfitted) in &mut roots {
        if node.position_type != PositionType::Absolute {
            continue;
        }
        let own = match unfitted {
            Some(Unfitted(own)) => *own,
            None => {
                let own = [node.left, node.top, node.right, node.bottom];
                commands.entity(entity).insert(Unfitted(own));
                own
            }
        };
        let [left, top, right, bottom] = pushed_in(own, inset);
        if [node.left, node.top, node.right, node.bottom] != [left, top, right, bottom] {
            (node.left, node.top, node.right, node.bottom) = (left, top, right, bottom);
        }
    }
}
