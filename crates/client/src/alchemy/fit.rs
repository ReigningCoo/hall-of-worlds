//! Start and the product below the steps once the process is wider than the
//! room beside them (`craft_panel::fit_side`): the panel grows taller instead.

use bevy::prelude::*;

use super::bench::Bench;
use super::boxes::COLUMN;
use crate::craft_panel::fit_side as fit;
use crate::dom::Dom;
use crate::widgets::SideBelow;

/// The panel's halves, as `markup::ALCHEMY` writes them.
const HALVES: SideBelow = SideBelow {
    body: "alchemy/body",
    steps: "alchemy/left",
    steps_width: 480.0,
    side_width: 220.0,
};

/// The gap between steps in the process row (`rows::row_node`).
const GAP: f32 = 8.0;

/// How wide the process row is: each step's column and the end place.
pub(super) fn process_width(steps: usize) -> f32 {
    let columns = steps as f32 + 1.0;
    columns * COLUMN + (columns - 1.0) * GAP
}

/// Lays the halves out again when the process's width passes the room
/// beside the side, or the panel opens.
pub(super) fn fit_side(bench: Res<Bench>, mut dom: Dom, mut laid: Local<Option<(Entity, u32)>>) {
    let wide = process_width(bench.steps.len());
    fit(&mut dom, &HALVES, (bench.document, wide), &mut laid);
}
