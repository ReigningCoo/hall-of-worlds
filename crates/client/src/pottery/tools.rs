//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's picture, or an icon for the wheel and the kiln, a bench's own),
//! when one is locked, a step's width with its boxes under it, and the
//! panel's ids.

use bevy::prelude::*;
use shared::item::{Inventory, Quality};
use shared::lang::{Args, Lang};
use shared::pottery::Tool;
use shared::skill::{SkillId, Skills};

use super::here::ShopNow;
use crate::common::written;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "pottery";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(tool: Tool) -> &'static str {
    match tool {
        Tool::WedgingWire => "pottery-does-wedging-wire",
        Tool::Wheel => "pottery-does-wheel",
        Tool::TurningTool => "pottery-does-turning-tool",
        Tool::GlazeMop => "pottery-does-glaze-mop",
        Tool::Kiln => "pottery-does-kiln",
    }
}

/// The wheel's and the kiln's icons (no items: a bench's own).
#[derive(Resource)]
pub(super) struct StepIcons {
    wheel: Handle<Image>,
    kiln: Handle<Image>,
}

impl FromWorld for StepIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            wheel: assets.load("icons/delapouite/stone-wheel.png"),
            kiln: assets.load("icons/delapouite/furnace.png"),
        }
    }
}

impl StepIcons {
    pub(super) fn of(&self, tool: Tool) -> Handle<Image> {
        match tool {
            Tool::Wheel => self.wheel.clone(),
            Tool::Kiln => self.kiln.clone(),
            _ => Handle::default(),
        }
    }
}

/// A step as drawn: its tool's picture or the bench's icon, `edge` (red
/// when not to hand, else the quality of the tool used) and `tip`.
pub(super) fn step_look(tool: Tool, icons: &StepIcons, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        icon: icons.of(tool),
        item: tool.item(),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a step can't be chosen now, if it can't: the wheel away from a
/// Potter's Wheel, the kiln away from a Kiln (their sub-skills come by
/// practice there), or a carried tool's sub-skill not known yet (learnt on
/// first carrying it).
pub(super) fn locked_why(
    tool: Tool,
    skills: &Skills,
    shop: &ShopNow,
    lang: &Lang,
) -> Option<String> {
    let say = |id: &str, args: Args| Some(written(lang.render(id, &args)));
    match tool {
        Tool::Wheel if !shop.wheel => say("pottery-locked-wheel", Args::new()),
        Tool::Kiln if !shop.kiln => say("pottery-locked-kiln", Args::new()),
        Tool::Wheel | Tool::Kiln => None,
        _ => {
            let id = SkillId::find(tool.sub_skill())?;
            if skills.knows(id) {
                return None;
            }
            let args = Args::new()
                .text("tool", tool.name())
                .text("skill", id.name());
            say("pottery-locked-skill", args)
        }
    }
}

/// A locked step: pale, its tip saying why, then what it does.
pub(super) fn locked_look(tool: Tool, why: &str, icons: &StepIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(tool), lang);
    ToolLook {
        locked: true,
        ..step_look(tool, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::pot_tool`: the Potter's Wheel's, else the best carried,
/// else a town's at Common); the wheel's and kiln's Common where there is
/// one. `None` when it isn't to hand.
pub(super) fn used_quality(tool: Tool, carried: &Inventory, shop: &ShopNow) -> Option<Quality> {
    let used = carried.pot_tool(tool, &shop.potshop())?;
    Some(used.quality.unwrap_or(Quality::Common))
}

/// A step's name, with "(not to hand)" when its tool isn't.
pub(super) fn step_name(tool: Tool, quality: Option<Quality>, lang: &Lang) -> String {
    match quality {
        Some(_) => tool.name().to_owned(),
        None => {
            let args = Args::new().text("tool", tool.name());
            written(lang.render("pottery-not-to-hand", &args))
        }
    }
}

/// A widget id for the debug API: `pottery/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
