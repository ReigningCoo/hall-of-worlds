//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's picture, or a barrel for the Vat), when one is locked, a step's
//! width with its boxes under it, and the panel's ids.

use bevy::prelude::*;
use shared::item::{Inventory, ItemKind, Quality};
use shared::lang::Lang;
use shared::leatherwork::Tool;
use shared::skill::{SkillId, Skills};

use super::bench::Step;
use super::here::ShopNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "leatherwork";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(step: Step) -> &'static str {
    match step {
        Step::Tool(Tool::RoundKnife) => "leatherwork-does-round-knife",
        Step::Tool(Tool::Awl) => "leatherwork-does-awl",
        Step::Tool(Tool::Last) => "leatherwork-does-last",
        Step::Tool(Tool::Stamps) => "leatherwork-does-stamps",
        Step::Vat => "leatherwork-does-vat",
    }
}

/// The item a step is drawn as: its tool; the Vat keeps its icon.
pub(super) fn step_item(step: Step) -> Option<ItemKind> {
    step.tool().map(Tool::item)
}

/// The Vat's icon, and one for anything with no picture.
#[derive(Resource)]
pub(super) struct StepIcons {
    vat: Handle<Image>,
}

impl FromWorld for StepIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            vat: assets.load("icons/delapouite/barrel.png"),
        }
    }
}

impl StepIcons {
    pub(super) fn of(&self, step: Step) -> Handle<Image> {
        match step {
            Step::Vat => self.vat.clone(),
            Step::Tool(_) => Handle::default(),
        }
    }
}

/// A step as drawn: its tool's picture or the Vat's icon, `edge` (red when
/// not to hand, else the quality of the tool used) and `tip`.
pub(super) fn step_look(step: Step, icons: &StepIcons, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        icon: icons.of(step),
        item: step_item(step),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a step can't be chosen now, if it can't: a tool's sub-skill not
/// known yet (learnt on first carrying it), or the Vat away from a Tannery.
pub(super) fn locked_why(step: Step, skills: &Skills, shop: &ShopNow) -> Option<String> {
    match step {
        Step::Vat if !shop.has_vat() => Some(
            "Vat (only at a Tannery: face one, or be in a town with a leatherworker)".to_owned(),
        ),
        Step::Vat => None,
        Step::Tool(tool) => {
            let id = SkillId::find(tool.sub_skill())?;
            (!skills.knows(id)).then(|| {
                format!(
                    "{} (not known yet, carry one to learn {})",
                    tool.name(),
                    id.name()
                )
            })
        }
    }
}

/// A locked step: pale, its tip saying why, then what it does.
pub(super) fn locked_look(step: Step, why: &str, icons: &StepIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(step), lang);
    ToolLook {
        locked: true,
        ..step_look(step, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::leather_tool`: the bench's, else the best carried, else a
/// town's at Common); the Vat's is Common where there is one. `None` when
/// it isn't to hand.
pub(super) fn used_quality(step: Step, carried: &Inventory, shop: &ShopNow) -> Option<Quality> {
    match step {
        Step::Vat => shop.has_vat().then_some(Quality::Common),
        Step::Tool(tool) => {
            let used = carried.leather_tool(tool, &shop.making())?;
            Some(used.quality.unwrap_or(Quality::Common))
        }
    }
}

/// A step's name, with "(not to hand)" when its tool isn't.
pub(super) fn step_name(step: Step, quality: Option<Quality>) -> String {
    match quality {
        Some(_) => step.name().to_owned(),
        None => format!("{} (not to hand)", step.name()),
    }
}

/// A widget id for the debug API: `leatherwork/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
