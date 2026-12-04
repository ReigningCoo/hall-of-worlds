//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's icon, until the tools have models of their own: tailoring plan
//! PR 7), when one is locked, a step's width with its boxes under
//! it, and the panel's ids.

use bevy::prelude::*;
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

/// Each tool's icon.
#[derive(Resource)]
pub(super) struct StepIcons([Handle<Image>; 6]);

impl FromWorld for StepIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self(Tool::ALL.map(|tool| assets.load(icon_path(tool))))
    }
}

impl StepIcons {
    pub(super) fn of(&self, tool: Tool) -> Handle<Image> {
        self.0[tool.index()].clone()
    }
}

/// A tool's icon file.
fn icon_path(tool: Tool) -> &'static str {
    match tool {
        Tool::Cards => "icons/lorc/comb.png",
        Tool::Spindle => "icons/skoll/spinning-top.png",
        Tool::BandLoom => "icons/delapouite/sewing-string.png",
        Tool::Vat => "icons/lorc/cauldron.png",
        Tool::Shears => "icons/delapouite/shears.png",
        Tool::Needle => "icons/lorc/sewing-needle.png",
    }
}

/// A step as drawn: its tool's icon, `edge` (red when not to hand, else
/// the quality of the tool used) and `tip`.
pub(super) fn step_look(tool: Tool, icons: &StepIcons, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        icon: icons.of(tool),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a tool can't be chosen now, if it can't: its sub-skill not known
/// yet (learnt on first carrying one).
pub(super) fn locked_why(tool: Tool, skills: &Skills) -> Option<String> {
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
pub(super) fn locked_look(tool: Tool, why: &str, icons: &StepIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(tool), lang);
    ToolLook {
        locked: true,
        ..step_look(tool, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::tailor_tool`: the bench's, else the best carried, else a
/// town's at Common); `None` when it isn't to hand.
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
