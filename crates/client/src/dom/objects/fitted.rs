//! An item made smaller to fit the room its `object` gives it (`width` and
//! `height`), such as a longsword's eight cells in a row of a list.

use bevy::prelude::*;

/// How much smaller something `size` pixels is drawn to fit in `given`: 1
/// when it fits already, or no room is given.
pub(super) fn fitted(size: Vec2, given: Option<(f32, f32)>) -> f32 {
    given.map_or(1.0, |(width, height)| {
        (Vec2::new(width, height) / size).min_element().min(1.0)
    })
}

/// The room it takes once drawn.
pub(super) fn room(size: Vec2) -> Node {
    Node {
        width: px(size.x),
        height: px(size.y),
        flex_shrink: 0.0,
        ..default()
    }
}

/// Its own size drawn at `scale`, over its room: a node is scaled about its
/// middle, so the two middles are put together.
pub(super) fn shrunk(size: Vec2, scale: f32) -> impl Bundle {
    let over = size * (scale - 1.0) / 2.0;
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(over.x),
        top: px(over.y),
        ..room(size)
    };
    (node, UiTransform::from_scale(Vec2::splat(scale)))
}
