//! How a kitchen tool is drawn as a tool (`craft_panel`: an octagon of one
//! size with the tool's picture, an item's or, for the Knife and the Oven,
//! an icon), the width of a step with its drop spaces under it, and the
//! panel's widget ids.

use bevy::prelude::*;
use shared::cooking::Tool;
use shared::item::ItemKind;

use super::spaces::SpaceIcons;
use crate::craft_panel::{EMPTY_TINT, ToolLook};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two drop spaces side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "cooking";

/// The item a tool is drawn as; the Oven has none, and a knife's picture
/// needs its rolled blade (their icons instead: `SpaceIcons::tool`).
pub(super) fn tool_item(tool: Tool) -> Option<ItemKind> {
    match tool {
        Tool::Pan => Some(ItemKind::Pan),
        Tool::Cauldron => Some(ItemKind::Cauldron),
        Tool::Bowl => Some(ItemKind::Bowl),
        Tool::Sieve => Some(ItemKind::Sieve),
        Tool::Mortar => Some(ItemKind::MortarAndPestle),
        Tool::Knife | Tool::Oven => None,
    }
}

/// A kitchen tool as a tool: its picture, `edge` (red when not to hand or
/// past the steps allowed, else the quality of the one used) and `tip`.
pub(super) fn tool_look(tool: Tool, edge: ToolEdge, tip: String, icons: &SpaceIcons) -> ToolLook {
    let item = tool_item(tool);
    ToolLook {
        icon: if item.is_none() {
            icons.tool(tool)
        } else {
            Handle::default()
        },
        item,
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        icon_tint: Some(EMPTY_TINT.with_alpha(1.0)),
        ..Default::default()
    }
}

/// A widget id for the debug API: `cooking/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
