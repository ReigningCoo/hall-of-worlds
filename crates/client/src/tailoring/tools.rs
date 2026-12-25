//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's picture), when one is locked, a step's width with its boxes under
//! it, and the panel's ids.

use shared::item::{Inventory, Quality};
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};
use shared::tailoring::Tool;

use super::here::ShopNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "tailoring";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(tool: Tool) -> &'static str {
    match tool {
        Tool::Cards => "tailoring-does-cards",
        Tool::Spindle => "tailoring-does-spindle",
        Tool::BandLoom => "tailoring-does-band-loom",
        Tool::Vat => "tailoring-does-vat",
        Tool::Shears => "tailoring-does-shears",
        Tool::Needle => "tailoring-does-needle",
    }
}

/// A step as drawn: its tool's picture, `edge` (red when not to hand,
/// else the quality of the tool used) and `tip`.
pub(super) fn step_look(tool: Tool, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        item: Some(tool.item()),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a tool can't be chosen now, if it can't: its sub-skill not known
/// yet (learnt on first carrying one). A Loom or Spinning Wheel faced serves
/// as its tool itself (`Tailorshop::serves_as`), known or not.
pub(super) fn locked_why(tool: Tool, skills: &Skills, shop: &ShopNow) -> Option<String> {
    if shop.bench.is_some() && shop.tailorshop().serves_as(tool) {
        return None;
    }
    let id = SkillId::find(tool.sub_skill())?;
    (!skills.knows(id)).then(|| {
        format!(
            "{} (not known yet, carry one to learn {})",
            tool.name(),
            id.name()
        )
    })
}

/// A locked tool: pale, its tip saying why, then what it does.
pub(super) fn locked_look(tool: Tool, why: &str, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(tool), lang);
    ToolLook {
        locked: true,
        ..step_look(tool, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::tailor_tool`: the bench's, else the best carried, else a
/// town's, or a Loom or Spinning Wheel itself, at Common); `None` when it
/// isn't to hand.
pub(super) fn used_quality(tool: Tool, carried: &Inventory, shop: &ShopNow) -> Option<Quality> {
    let used = carried.tailor_tool(tool, &shop.tailorshop())?;
    Some(used.quality.unwrap_or(Quality::Common))
}

/// A step's name, with "(not to hand)" when its tool isn't.
pub(super) fn step_name(tool: Tool, quality: Option<Quality>) -> String {
    match quality {
        Some(_) => tool.name().to_owned(),
        None => format!("{} (not to hand)", tool.name()),
    }
}

/// A widget id for the debug API: `tailoring/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
