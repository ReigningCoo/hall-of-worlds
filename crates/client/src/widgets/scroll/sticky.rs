//! Headers that stay in sight while what they head scrolls (`dom`'s open
//! `summary`s): each sticks at the top of the scroll area it is in, under
//! those of the rows it is inside, until the end of its own row. They are
//! moved by `UiTransform`, which layout never sees, so nothing else moves;
//! drawing and the pointer go by where they are moved to.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::ScrollArea;
use crate::widgets::logical_rect;

/// On something in a scroll area: it sticks at the area's top until the end
/// of `within` (what it heads, which holds it).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sticky {
    pub within: Entity,
}

/// On something drawn in front of what is beside it so a stuck header
/// covers what scrolls under it: the header and what holds it, up to the
/// area. Put back to `ZIndex(0)` once nothing there sticks.
#[derive(Component)]
pub(in crate::widgets) struct Lifted;

/// How far in front a stuck header is drawn, and what holds it (up to the
/// area): a header over the rows it heads, which may hold stuck ones too.
const HEADER: i32 = 2;
const HOLDER: i32 = 1;

/// Where an area's contents were last laid out from: what scrolled since
/// moves everything by as much before layout shows it.
#[derive(Component, Clone, Copy, Default)]
pub(in crate::widgets) struct LaidOutAt(f32);

/// How far down to move a header whose top is `natural_top` (as laid out)
/// and `height` tall: to `stack` below the area's top, but never past `end`,
/// the bottom of what it heads, and never up. All in screen pixels.
pub(super) fn sticky_offset(
    natural_top: f32,
    height: f32,
    area_top: f32,
    stack: f32,
    end: f32,
) -> f32 {
    let most = (end - natural_top - height).max(0.0);
    (area_top + stack - natural_top).clamp(0.0, most)
}

/// Where nodes are on screen, as laid out last.
type Rects<'w, 's> = Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>;

/// Where a node was laid out: its top without being moved, and its height.
fn laid_out(rects: &Rects, moved: &Query<&mut UiTransform>, entity: Entity) -> Option<(f32, f32)> {
    let (node, global) = rects.get(entity).ok()?;
    let (corner, size) = logical_rect(node, global);
    let by = match moved.get(entity).ok().map(|moved| moved.translation.y) {
        Some(Val::Px(by)) => by,
        _ => 0.0,
    };
    Some((corner.y - by, size.y))
}

/// Before layout: moves every sticky thing to where it sticks now, from last
/// frame's layout and what has scrolled since, and lifts it in front.
#[allow(clippy::too_many_arguments)]
pub(in crate::widgets) fn stick(
    mut commands: Commands,
    stickies: Query<(Entity, &Sticky)>,
    mut areas: Query<(&ScrollPosition, Option<&mut LaidOutAt>), With<ScrollArea>>,
    parents: Query<&ChildOf>,
    rects: Rects,
    mut moved: Query<&mut UiTransform>,
    lifted: Query<Entity, With<Lifted>>,
    zs: Query<&ZIndex>,
) {
    // Each sticky thing, the area it is in and everything between.
    let mut found = Vec::new();
    for (entity, sticky) in &stickies {
        let chain: Vec<Entity> = parents.iter_ancestors(entity).collect();
        if let Some(at) = chain.iter().position(|&up| areas.contains(up)) {
            found.push((entity, *sticky, chain[at], chain[..at].to_vec()));
        }
    }
    let mut wanted = Vec::new();
    for (entity, sticky, area, between) in &found {
        let (Some((top, height)), Some((area_top, _)), Some((end_top, end_height))) = (
            laid_out(&rects, &moved, *entity),
            laid_out(&rects, &moved, *area),
            laid_out(&rects, &moved, sticky.within),
        ) else {
            continue;
        };
        let Ok((position, seen)) = areas.get(*area) else {
            continue;
        };
        let scrolled = position.y - seen.map_or(position.y, |seen| seen.0);
        // Under the headers of the rows this one is inside.
        let above = found.iter().filter(|(other, other_sticky, other_area, _)| {
            other != entity && other_area == area && between.contains(&other_sticky.within)
        });
        let stack: f32 = above
            .filter_map(|(other, ..)| laid_out(&rects, &moved, *other).map(|(_, tall)| tall))
            .sum();
        let end = end_top - scrolled + end_height;
        let by = sticky_offset(top - scrolled, height, area_top, stack, end);
        if let Ok(mut shown) = moved.get_mut(*entity)
            && shown.translation.y != Val::Px(by)
        {
            shown.translation.y = Val::Px(by);
        }
        wanted.push((*entity, HEADER));
        wanted.extend(between.iter().map(|&up| (up, HOLDER)));
    }
    for entity in &lifted {
        if !wanted.iter().any(|(lift, _)| *lift == entity) {
            commands
                .entity(entity)
                .try_remove::<Lifted>()
                .try_insert(ZIndex(0));
            if let Ok(mut shown) = moved.get_mut(entity)
                && shown.translation.y != Val::Px(0.0)
            {
                shown.translation.y = Val::Px(0.0);
            }
        }
    }
    for (entity, z) in wanted {
        // (Something given a `ZIndex` of its own keeps it.)
        let at = zs.get(entity).map_or(0, |z| z.0);
        let own = !lifted.contains(entity) && at != 0;
        if !own && at != z {
            commands.entity(entity).try_insert((Lifted, ZIndex(z)));
        }
    }
    // What layout will scroll the areas to now.
    for (position, seen) in &mut areas {
        if let Some(mut seen) = seen {
            seen.0 = position.y;
        }
    }
}

#[cfg(test)]
mod tests;
