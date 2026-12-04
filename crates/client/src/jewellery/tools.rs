//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's picture, the Lap's a wheel), when one is locked, a step's width
//! with its boxes under it, and the panel's ids.

use bevy::prelude::*;
use shared::item::{Inventory, Quality};
use shared::jewellery::{Row, Tool};
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};

use super::here::ShopNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "jewellery";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(tool: Tool) -> &'static str {
    match tool {
        Tool::Crucible => "jewellery-does-crucible",
        Tool::DrawPlate => "jewellery-does-draw-plate",
        Tool::Hammer => "jewellery-does-hammer",
        Tool::Pliers => "jewellery-does-pliers",
        Tool::Blowpipe => "jewellery-does-blowpipe",
        Tool::Graver => "jewellery-does-graver",
        Tool::Burnisher => "jewellery-does-burnisher",
        Tool::Lap => "jewellery-does-lap",
    }
}

/// A step as drawn: its tool's picture (its `icon` when it has one: the
/// Lap, which is no item, and tools whose items have no model yet), `edge`
/// (red when not to hand, else the quality of the tool used) and `tip`.
pub(super) fn step_look(tool: Tool, icon: &Handle<Image>, edge: ToolEdge, tip: String) -> ToolLook {
    let drawn = *icon == Handle::default();
    ToolLook {
        item: tool.item().filter(|_| drawn),
        icon: icon.clone(),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a tool can't be chosen now, if it can't: its sub-skill not known
/// yet (learnt on first carrying one; Gem Cutting on first working at a
/// Lapidary Wheel, so the Lap is offered there before it is known).
pub(super) fn locked_why(tool: Tool, skills: &Skills, shop: &ShopNow) -> Option<String> {
    let id = SkillId::find(tool.sub_skill())?;
    if skills.knows(id) || (tool == Tool::Lap && shop.lapidary) {
        return None;
    }
    Some(match tool {
        Tool::Lap => format!(
            "{} (not known yet, work at a Lapidary Wheel to learn {})",
            tool.name(),
            id.name()
        ),
        _ => format!(
            "{} (not known yet, carry one to learn {})",
            tool.name(),
            id.name()
        ),
    })
}

/// A locked tool: pale, its tip saying why, then what it does.
pub(super) fn locked_look(tool: Tool, icon: &Handle<Image>, why: &str, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(tool), lang);
    ToolLook {
        locked: true,
        ..step_look(tool, icon, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::jewel_tool`: the bench's, else the best carried, else a
/// town's at Common; the Lap a Lapidary Wheel's, drawn as Common); `None`
/// when it isn't to hand.
pub(super) fn used_quality(tool: Tool, carried: &Inventory, shop: &ShopNow) -> Option<Quality> {
    let used = carried.jewel_tool(tool, Row::Top, &shop.jewelshop())?;
    Some(used.quality.unwrap_or(Quality::Common))
}

/// A step's name, with "(not to hand)" when its tool isn't.
pub(super) fn step_name(tool: Tool, quality: Option<Quality>) -> String {
    match quality {
        Some(_) => tool.name().to_owned(),
        None => format!("{} (not to hand)", tool.name()),
    }
}

/// A widget id for the debug API: `jewellery/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
