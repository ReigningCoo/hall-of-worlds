//! The filters, Self, Friend and Enemy: three round toggles over the steps
//! (owner, 2026-11-28), each on or off by itself (none on is allowed), pale
//! when off and dark when on, greyed until the first step is a where for
//! them to filter. A click or tap turns one on or off (`drag.rs`).

use bevy::prelude::*;
use shared::spell::Filters;

use super::nodes::id;
use super::piece::FilterKind;
use crate::dom::Solid;
use crate::widgets::{HoverTip, INK};

/// A filter's toggle.
#[derive(Component, Clone, Copy)]
pub(super) struct ToggleNode(pub(super) FilterKind);

/// How wide a toggle is.
const SIZE: f32 = 40.0;
/// On: dark, the icon light.
const ON: Color = Color::srgb(0.3, 0.2, 0.12);
/// Off: pale, the icon dark.
const OFF: Color = Color::srgb(0.95, 0.9, 0.78);
/// Greyed, with no where first to filter.
const GREYED: f32 = 0.35;

pub(super) fn draw_toggles(
    row: &mut ChildSpawnerCommands,
    filters: Filters,
    usable: bool,
    assets: &AssetServer,
) {
    let node = Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(6),
        align_items: AlignItems::Center,
        ..default()
    };
    row.spawn(node).with_children(|row| {
        for filter in FilterKind::ALL {
            spawn_toggle(row, (filter, filter.of(filters)), usable, assets);
        }
    });
}

/// One toggle: a circle with the filter's icon.
fn spawn_toggle(
    row: &mut ChildSpawnerCommands,
    (filter, on): (FilterKind, bool),
    usable: bool,
    assets: &AssetServer,
) {
    let alpha = if usable { 1.0 } else { GREYED };
    let (fill, icon) = match on {
        true => (ON, Color::WHITE),
        false => (OFF, INK),
    };
    let node = Node {
        width: px(SIZE),
        height: px(SIZE),
        padding: UiRect::all(px(6)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    let image = ImageNode::new(assets.load(filter.icon())).with_color(icon.with_alpha(alpha));
    let filling = Node {
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let marks = (ToggleNode(filter), id("filter", filter as usize), Solid);
    row.spawn((node, BackgroundColor(fill.with_alpha(alpha))))
        .insert((
            BorderColor::from(INK.with_alpha(alpha)),
            HoverTip(filter.tip()),
        ))
        .insert(marks)
        .with_child((filling, image));
}
