//! The filters, Self, Friend and Enemy: three round toggles over the steps
//! (owner, 2026-11-28), each on or off by itself (none on is allowed), pale
//! when off and dark when on, greyed until the first step is a where for
//! them to filter, and Self while it is one that never hits its caster, its
//! tip saying so (owner); one already on can still be turned off. A click or
//! tap turns one on or off (`drag.rs`).

use bevy::prelude::*;
use shared::spell::{Filters, Where};

use super::draft::may_go_on;
use super::nodes::id;
use super::piece::FilterKind;
use super::words::self_misses_words;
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
/// Greyed, with no where first it can go on.
const GREYED: f32 = 0.35;

/// The toggles, with `place` the where they go on, if any.
pub(super) fn draw_toggles(
    row: &mut ChildSpawnerCommands,
    filters: Filters,
    place: Option<Where>,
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
            spawn_toggle(row, (filter, filter.of(filters)), place, assets);
        }
    });
}

/// One toggle: a circle with the filter's icon.
fn spawn_toggle(
    row: &mut ChildSpawnerCommands,
    (filter, on): (FilterKind, bool),
    place: Option<Where>,
    assets: &AssetServer,
) {
    let usable = place.is_some_and(|place| on || may_go_on(filter, place));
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
            HoverTip(toggle_tip(filter, place)),
        ))
        .insert(marks)
        .with_child((filling, image));
}

/// A toggle's tip: what the filter does, or why it can't go on `place`.
pub(super) fn toggle_tip(filter: FilterKind, place: Option<Where>) -> String {
    match place {
        Some(place) if !may_go_on(filter, place) => self_misses_words(place),
        _ => filter.tip(),
    }
}
