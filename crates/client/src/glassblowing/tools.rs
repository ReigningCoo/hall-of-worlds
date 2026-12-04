//! How a step is drawn (`craft_panel`: an octagon of one size with its
//! tool's picture, or a furnace for the Lehr, the Glass Furnace's own),
//! when one is locked, a step's width with its boxes under it, and the
//! panel's ids.

use bevy::prelude::*;
use shared::glassblowing::Tool;
use shared::item::{Inventory, Quality};
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};

use super::here::WorksNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "glassblowing";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(step: Tool) -> &'static str {
    match step {
        Tool::GlassPot => "glassblowing-does-glass-pot",
        Tool::BlowingIron => "glassblowing-does-blowing-iron",
        Tool::Jacks => "glassblowing-does-jacks",
        Tool::Pontil => "glassblowing-does-pontil",
        Tool::Lehr => "glassblowing-does-lehr",
    }
}

/// The Lehr's icon (a Glass Furnace's own, with no item to draw).
#[derive(Resource)]
pub(super) struct StepIcons {
    lehr: Handle<Image>,
}

impl FromWorld for StepIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            lehr: assets.load("icons/delapouite/furnace.png"),
        }
    }
}

impl StepIcons {
    pub(super) fn of(&self, step: Tool) -> Handle<Image> {
        match step.item() {
            None => self.lehr.clone(),
            Some(_) => Handle::default(),
        }
    }
}

/// A step as drawn: its tool's picture or the Lehr's icon, `edge` (red
/// when not to hand, else the quality of the tool used) and `tip`.
pub(super) fn step_look(step: Tool, icons: &StepIcons, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        icon: icons.of(step),
        item: step.item(),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// Why a step can't be chosen now, if it can't: a tool's sub-skill not
/// known yet (learnt on first carrying it), or the Lehr away from a Glass
/// Furnace (its Annealing learnt by working at one).
pub(super) fn locked_why(step: Tool, skills: &Skills, works: &WorksNow) -> Option<String> {
    if step == Tool::Lehr {
        return (!works.has_lehr()).then(|| {
            "Lehr (only at a Glass Furnace: face one, or be in a town with a Glassworks)".to_owned()
        });
    }
    let id = SkillId::find(step.sub_skill())?;
    (!skills.knows(id)).then(|| {
        format!(
            "{} (not known yet, carry one to learn {})",
            step.name(),
            id.name()
        )
    })
}

/// A locked step: pale, its tip saying why, then what it does.
pub(super) fn locked_look(step: Tool, why: &str, icons: &StepIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(step), lang);
    ToolLook {
        locked: true,
        ..step_look(step, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tool
/// (`Inventory::glass_tool`: the furnace's, else the best carried, else a
/// town's at Common); the Lehr's is Common where there is one. `None` when
/// it isn't to hand.
pub(super) fn used_quality(step: Tool, carried: &Inventory, works: &WorksNow) -> Option<Quality> {
    let used = carried.glass_tool(step, &works.glassworks())?;
    Some(used.quality.unwrap_or(Quality::Common))
}

/// A step's name, with "(not to hand)" when its tool isn't.
pub(super) fn step_name(step: Tool, quality: Option<Quality>) -> String {
    match quality {
        Some(_) => step.name().to_owned(),
        None => format!("{} (not to hand)", step.name()),
    }
}

/// A widget id for the debug API: `glassblowing/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
