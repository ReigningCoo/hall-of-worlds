//! Start and the product below the steps once the rows are wider than the
//! room beside them (`craft_panel::fit_side`): the panel grows taller.

use bevy::prelude::*;

use super::bench::Bench;
use super::tools::COLUMN;
use crate::craft_panel::fit_side as fit;
use crate::dom::Dom;
use crate::widgets::SideBelow;

/// The panel's halves, as `markup::JEWELLERY` writes them.
const HALVES: SideBelow = SideBelow {
    body: "jewellery/body",
    steps: "jewellery/left",
    steps_width: 480.0,
    side_width: 220.0,
};

/// The gap between columns (`rows::grid_node`).
const GAP: f32 = 8.0;

/// How wide the rows are: `columns` columns of a step's width.
pub(super) fn rows_width(columns: u8) -> f32 {
    let columns = f32::from(columns.max(1));
    columns * COLUMN + (columns - 1.0) * GAP
}

/// Lays the halves out again when the rows' width passes the room beside
/// the side, or the panel opens.
pub(super) fn fit_side(bench: Res<Bench>, mut dom: Dom, mut laid: Local<Option<(Entity, u32)>>) {
    let wide = rows_width(bench.layout().columns);
    fit(&mut dom, &HALVES, (bench.document, wide), &mut laid);
}
