//! A step of a jewellery process (jewellery plan PR 2): its tool, where it
//! stands in the panel's two rows, and the tool's quality. As Cooking's, the
//! rows work apart until a join takes both: the top row the main piece (a
//! ring's band, a necklace's strand, a rough gem, a ring or necklace whose
//! gems are reset), the bottom row a necklace's ornament.

use serde::{Deserialize, Serialize};

use super::Tool;
use crate::item::Quality;

/// Where a step stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Row {
    Top,
    Bottom,
    /// Over both rows: joins the ornament to the strand. Steps after it work
    /// the joined piece, in the top row.
    Join,
}

/// One step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JewelStep {
    pub tool: Tool,
    pub row: Row,
    /// The tool's quality; none for the Lap (a Lapidary Wheel's own).
    pub quality: Option<Quality>,
}

impl JewelStep {
    /// A step in the top row.
    pub fn top(tool: Tool, quality: Option<Quality>) -> Self {
        Self {
            tool,
            row: Row::Top,
            quality,
        }
    }

    /// A step in the bottom row.
    pub fn bottom(tool: Tool, quality: Option<Quality>) -> Self {
        Self {
            tool,
            row: Row::Bottom,
            quality,
        }
    }

    /// A join.
    pub fn join(tool: Tool, quality: Option<Quality>) -> Self {
        Self {
            tool,
            row: Row::Join,
            quality,
        }
    }
}

/// The tools of `steps`.
pub fn tools_of(steps: &[JewelStep]) -> Vec<Tool> {
    steps.iter().map(|step| step.tool).collect()
}
