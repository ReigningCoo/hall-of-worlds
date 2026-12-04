//! Start and the product below the steps once the row is wider than the
//! room beside them (`craft_panel::fit_side`): the panel grows taller.

use bevy::prelude::*;

use super::bench::Bench;
use super::tools::COLUMN;
use crate::craft_panel::fit_side as fit;
use crate::dom::Dom;
use crate::widgets::SideBelow;

/// The panel's halves, as `markup::GLASSBLOWING` writes them.
const HALVES: SideBelow = SideBelow {
    body: "glassblowing/body",
    steps: "glassblowing/left",
    steps_width: 480.0,
    side_width: 220.0,
};

/// The gap between steps in the row (`rows::row_node`).
const GAP: f32 = 8.0;

/// How wide the row is: each step's column and the end place.
pub(super) fn row_width(steps: usize) -> f32 {
    let columns = steps as f32 + 1.0;
    columns * COLUMN + (columns - 1.0) * GAP
}

/// Lays the halves out again when the row's width passes the room beside
/// the side, or the panel opens.
pub(super) fn fit_side(bench: Res<Bench>, mut dom: Dom, mut laid: Local<Option<(Entity, u32)>>) {
    let wide = row_width(bench.steps.len());
    fit(&mut dom, &HALVES, (bench.document, wide), &mut laid);
}
