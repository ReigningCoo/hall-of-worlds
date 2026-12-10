//! Keeping something where it was on screen while what is round it changes
//! size: a header pressed to open or close its row (`dom`'s `summary`) stays
//! under the pointer, rather than the area keeping its share (`keep`).

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::{ScrollArea, furthest};
use crate::widgets::logical_rect;

/// On something about to change what is round it: its top on screen now.
/// After the next layout its scroll area is moved to bring it back there.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ScrollAnchor {
    pub top: f32,
}

/// On an area moved to keep an anchor this frame: `keep_places` takes where
/// it now is as its share, rather than going back to its old one.
#[derive(Component)]
pub(super) struct Anchored;

/// How far to scroll to bring something whose top is now `now` back to
/// `was`, from `at` in an area that can go `most`.
pub(super) fn anchored_place(at: f32, now: f32, was: f32, most: f32) -> f32 {
    (at + now - was).clamp(0.0, most.max(0.0))
}

/// After layout, before `keep_places`: scrolls each anchor's area so it is
/// back where it was.
pub(in crate::widgets) fn keep_anchors(
    mut commands: Commands,
    anchors: Query<(Entity, &ScrollAnchor)>,
    parents: Query<&ChildOf>,
    rects: Query<(&ComputedNode, &UiGlobalTransform, Option<&UiTransform>)>,
    mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
) {
    for (entity, anchor) in &anchors {
        commands.entity(entity).try_remove::<ScrollAnchor>();
        let Some(area) = parents
            .iter_ancestors(entity)
            .find(|&up| areas.contains(up))
        else {
            continue;
        };
        let Ok((node, global, moved)) = rects.get(entity) else {
            continue;
        };
        // Where layout put it, without any sticking.
        let by = match moved.map(|moved| moved.translation.y) {
            Some(Val::Px(by)) => by,
            _ => 0.0,
        };
        let now = logical_rect(node, global).0.y - by;
        let Ok((area_node, mut position)) = areas.get_mut(area) else {
            continue;
        };
        let to = anchored_place(position.y, now, anchor.top, furthest(area_node));
        if position.y != to {
            position.y = to;
        }
        commands.entity(area).try_insert(Anchored);
    }
}
