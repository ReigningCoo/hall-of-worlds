//! An item's condition in grids (durability plan PR 1): a thin bar along the
//! bottom of anything not as good as new, filled by its condition in the
//! colour of how well it works (`common::condition_colour`), and a crack
//! across anything broken.

use bevy::prelude::*;
use shared::durability::{Condition, FULL};
use shared::item::Shape;

use super::CELL;
use crate::common::condition_colour;

/// The bar's height, and how far it sits inside the item's edge.
pub(super) const HEIGHT: f32 = 3.0;
const INSIDE: f32 = 2.0;

/// The empty part of the bar, and the crack.
const TRACK: Color = Color::srgba(0.05, 0.04, 0.03, 0.8);
const CRACK: Color = Color::srgba(0.08, 0.05, 0.04, 0.9);
/// Over a broken item: a little darker and redder.
const BROKEN_TINT: Color = Color::srgba(0.35, 0.05, 0.03, 0.3);

/// The crack's corners, as shares of the item's inside: a zigzag from the
/// top to the bottom.
const CRACK_POINTS: [Vec2; 4] = [
    Vec2::new(0.22, 0.0),
    Vec2::new(0.52, 0.42),
    Vec2::new(0.38, 0.6),
    Vec2::new(0.74, 1.0),
];
const CRACK_WIDTH: f32 = 2.0;

/// The condition to show for an item, if it isn't as good as new.
pub fn shown_condition(condition: Condition) -> Option<Condition> {
    (!condition.is_perfect()).then_some(condition)
}

/// The bar, and the crack if broken, over an item's cells. `edge` is how
/// thick its frame is. Not what the pointer is on, as the count.
pub(super) fn spawn_wear(
    parent: &mut ChildSpawnerCommands,
    condition: Option<Condition>,
    shape: Shape,
    corner: (f32, f32),
    edge: f32,
) {
    let Some(condition) = condition else {
        return;
    };
    let inside = edge + INSIDE;
    let left = corner.0 * CELL + inside;
    let top = corner.1 * CELL + inside;
    let width = shape.width as f32 * CELL - inside * 2.0;
    let height = shape.height as f32 * CELL - inside * 2.0;
    if condition.is_broken() {
        for (x, y) in shape.cells() {
            let cell = super::at_cell(corner.0 + x as f32, corner.1 + y as f32);
            parent.spawn((cell, BackgroundColor(BROKEN_TINT)));
        }
        spawn_crack(parent, Vec2::new(left, top), Vec2::new(width, height));
    }
    let bar = Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top + height - HEIGHT),
        width: px(width),
        height: px(HEIGHT),
        ..default()
    };
    let share = condition.now as f32 / FULL as f32;
    let colour = condition_colour(condition.effectiveness());
    parent
        .spawn((bar, BackgroundColor(TRACK)))
        .with_child((fill(share), BackgroundColor(colour)));
}

/// The condition left, filling the bar from the left.
fn fill(share: f32) -> Node {
    Node {
        width: percent(share * 100.0),
        height: percent(100.0),
        ..default()
    }
}

/// The tint and crack of something broken over a square `side` across: an
/// ability done with it.
pub fn broken_across(parent: &mut ChildSpawnerCommands, side: f32) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: px(side),
        height: px(side),
        border_radius: BorderRadius::all(px(4.0)),
        ..default()
    };
    parent.spawn((node, BackgroundColor(BROKEN_TINT)));
    spawn_crack(
        parent,
        Vec2::splat(INSIDE),
        Vec2::splat(side - INSIDE * 2.0),
    );
}

/// The crack across `size` from `corner`.
fn spawn_crack(parent: &mut ChildSpawnerCommands, corner: Vec2, size: Vec2) {
    for pair in CRACK_POINTS.windows(2) {
        parent.spawn(crack(corner + pair[0] * size, corner + pair[1] * size));
    }
}

/// One stroke of the crack, from `from` to `to`: a thin line turned about
/// its middle.
fn crack(from: Vec2, to: Vec2) -> impl Bundle {
    let middle = (from + to) / 2.0;
    let length = from.distance(to);
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(middle.x - length / 2.0),
        top: px(middle.y - CRACK_WIDTH / 2.0),
        width: px(length),
        height: px(CRACK_WIDTH),
        ..default()
    };
    let turned = UiTransform {
        rotation: Rot2::radians((to - from).to_angle()),
        ..default()
    };
    (node, turned, BackgroundColor(CRACK))
}

/// The bar in a slot (something worn), filling its bottom inside its edge,
/// and the tint if broken.
pub fn wear_in_slot(parent: &mut ChildSpawnerCommands, condition: Condition, edge: f32) {
    let Some(condition) = shown_condition(condition) else {
        return;
    };
    let inside = edge + INSIDE;
    if condition.is_broken() {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(edge),
            right: px(edge),
            top: px(edge),
            bottom: px(edge),
            ..default()
        };
        parent.spawn((node, BackgroundColor(BROKEN_TINT)));
    }
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(inside),
        right: px(inside),
        bottom: px(inside),
        height: px(HEIGHT),
        ..default()
    };
    let colour = condition_colour(condition.effectiveness());
    parent.spawn((node, BackgroundColor(TRACK))).with_child((
        fill(condition.now as f32 / FULL as f32),
        BackgroundColor(colour),
    ));
}
