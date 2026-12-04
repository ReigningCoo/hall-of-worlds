//! Where in the rows a step let go goes: the row nearer the point (by the
//! rows' end places), then before the first of that row's steps whose
//! middle is right of it (a join counts in both rows); none off the rows.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::jewellery::Row;

use super::rows::{EndNode, StepNode, StepRow};
use crate::widgets::logical_rect;

/// How far outside the rows a step still counts as on them, in pixels.
const MARGIN: f32 = 8.0;

/// Where the rows, their steps and their end places are.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Places<'w, 's> {
    canvas: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<StepRow>>,
    steps: Query<
        'w,
        's,
        (
            &'static StepNode,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    ends: Query<
        'w,
        's,
        (
            &'static EndNode,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
}

impl Places<'_, '_> {
    /// The row and the place in it a step let go at `at` (interface pixels)
    /// goes, counting the rows' steps but `except` (the step moved).
    pub(super) fn insert_at(&self, at: Vec2, except: Option<usize>) -> Option<(Row, usize)> {
        let (node, transform) = self.canvas.iter().next()?;
        let (corner, size) = logical_rect(node, transform);
        let mut right = corner.x + size.x;
        let mut bottom = corner.y + size.y;
        let mut rows: Vec<(Row, f32)> = Vec::new();
        for (end, node, transform) in &self.ends {
            let (corner, size) = logical_rect(node, transform);
            right = right.max(corner.x + size.x);
            bottom = bottom.max(corner.y + size.y);
            rows.push((end.0, corner.y + size.y / 2.0));
        }
        let inside = at.x >= corner.x - MARGIN
            && at.x <= right + MARGIN
            && at.y >= corner.y - MARGIN
            && at.y <= bottom + MARGIN;
        if !inside {
            return None;
        }
        let row = (rows.into_iter())
            .min_by(|a, b| (a.1 - at.y).abs().total_cmp(&(b.1 - at.y).abs()))
            .map_or(Row::Top, |(row, _)| row);
        let before = self.steps.iter().filter(|(step, node, transform)| {
            let in_row = step.1 == row || step.1 == Row::Join;
            let (corner, size) = logical_rect(node, transform);
            in_row && Some(step.0) != except && corner.x + size.x / 2.0 < at.x
        });
        Some((row, before.count()))
    }
}
