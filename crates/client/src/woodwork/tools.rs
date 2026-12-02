//! How a woodworking tool is drawn (`craft_panel`: an octagon of one size
//! with the tool's picture, or its icon for those with none), when one is
//! locked, a step's width with its boxes under it, and the panel's ids.

use bevy::prelude::*;
use shared::item::{Inventory, ItemKind, Quality};
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};
use shared::woodwork::Tool;

use super::here::ShopNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "woodwork";

/// What a tool does, as a message id in `craft.ftl`.
pub(super) fn does_id(tool: Tool) -> &'static str {
    match tool {
        Tool::Saw => "woodwork-does-saw",
        Tool::Axe => "woodwork-does-axe",
        Tool::Froe => "woodwork-does-froe",
        Tool::Drawknife => "woodwork-does-drawknife",
        Tool::Chisel => "woodwork-does-chisel",
        Tool::Lathe => "woodwork-does-lathe",
        Tool::Mallet => "woodwork-does-mallet",
    }
}

/// The item a tool is drawn as (woodwork plan PR 5): the Saw, Froe,
/// Drawknife and Chisel; the Axe and Mallet have no one picture (any
/// one-handed axe, the Mallet's rolled form) and the Lathe is no item, so
/// those keep their icons.
pub(super) fn tool_item(tool: Tool) -> Option<ItemKind> {
    match tool {
        Tool::Saw | Tool::Froe | Tool::Drawknife | Tool::Chisel => tool.item(),
        Tool::Axe | Tool::Lathe | Tool::Mallet => None,
    }
}

/// Each tool's icon, for those drawn without a picture (`tool_item`).
#[derive(Resource)]
pub(super) struct ToolIcons(Vec<Handle<Image>>);

impl FromWorld for ToolIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let path = |tool: Tool| match tool {
            Tool::Saw => "icons/delapouite/hand-saw.png",
            Tool::Axe => "icons/lorc/wood-axe.png",
            Tool::Froe => "icons/caro-asercion/froe-and-mallet.png",
            Tool::Drawknife => "icons/lorc/curvy-knife.png",
            Tool::Chisel => "icons/delapouite/chisel.png",
            Tool::Lathe => "icons/skoll/spinning-top.png",
            Tool::Mallet => "icons/delapouite/toy-mallet.png",
        };
        Self(Tool::ALL.map(|tool| assets.load(path(tool))).to_vec())
    }
}

impl ToolIcons {
    pub(super) fn of(&self, tool: Tool) -> Handle<Image> {
        self.0[tool.index()].clone()
    }
}

/// A tool as drawn: its picture or icon, `edge` (red when not to hand, else
/// the quality of the one used) and `tip`.
pub(super) fn tool_look(tool: Tool, icons: &ToolIcons, edge: ToolEdge, tip: String) -> ToolLook {
    let item = tool_item(tool);
    ToolLook {
        icon: match item {
            Some(_) => Handle::default(),
            None => icons.of(tool),
        },
        item,
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a tool can't be chosen now, if it can't: the Lathe away from a
/// Workbench (owner), any other until its sub-skill is known (learnt on
/// first carrying one).
pub(super) fn locked_why(tool: Tool, skills: &Skills, shop: &ShopNow) -> Option<String> {
    if tool == Tool::Lathe {
        return (!shop.workbench()).then(|| "Lathe (only at a Workbench)".to_owned());
    }
    let known = SkillId::find(tool.sub_skill()).is_some_and(|id| skills.knows(id));
    let skill = SkillId::find(tool.sub_skill()).map_or("its", SkillId::name);
    (!known).then(|| {
        format!(
            "{} (not known yet, carry one to learn {skill})",
            tool.name()
        )
    })
}

/// A locked tool: pale, its tip saying why, then what it does.
pub(super) fn locked_look(tool: Tool, why: &str, icons: &ToolIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(tool), lang);
    ToolLook {
        locked: true,
        ..tool_look(tool, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality of the tool a step would use, as the rules choose it
/// (`Inventory::woodwork_tool`: the Workbench's, else the best carried,
/// else a town's at Common; the Lathe's own); `None` when none is to hand.
pub(super) fn used_quality(tool: Tool, carried: &Inventory, shop: &ShopNow) -> Option<Quality> {
    let (step, _) = carried.woodwork_tool(tool, &shop.workshop())?;
    Some(step.quality.unwrap_or(Quality::Common))
}

/// A widget id for the debug API: `woodwork/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
