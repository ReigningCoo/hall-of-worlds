//! How a smithing step is drawn (`craft_panel`: an octagon of one size with
//! its tool's picture, smithing plan PR 10, or its icon for Weld and fold),
//! when one is locked, a step's width with its boxes under it, and the
//! panel's ids.

use bevy::prelude::*;
use shared::item::{Inventory, ItemKind, Quality};
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};
use shared::smithing::Step;

use super::here::SmithyNow;
use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two boxes side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "smithing";

/// What a step does, as a message id in `craft.ftl`.
pub(super) fn does_id(step: Step) -> &'static str {
    match step {
        Step::Forge => "smithing-does-forge",
        Step::Weld => "smithing-does-weld",
        Step::Swage => "smithing-does-swage",
        Step::Raise => "smithing-does-raise",
        Step::Draw => "smithing-does-draw",
        Step::WeaveMail => "smithing-does-weave-mail",
        Step::Harden => "smithing-does-harden",
        Step::Sharpen => "smithing-does-sharpen",
        Step::Finish => "smithing-does-finish",
        Step::Fit => "smithing-does-fit",
        Step::Found => "smithing-does-found",
    }
}

/// The item a step is drawn as: its first tool (the Anvil for Forge, the
/// Crucible for Found); Weld and fold keeps its icon, so it isn't drawn as
/// Forge is.
pub(super) fn step_item(step: Step) -> Option<ItemKind> {
    match step {
        Step::Weld => None,
        _ => step.tools().first().copied(),
    }
}

/// Each step's icon, for Weld and fold and for anything with no picture.
#[derive(Resource)]
pub(super) struct StepIcons(Vec<Handle<Image>>);

impl FromWorld for StepIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let path = |step: Step| match step {
            Step::Forge => "icons/lorc/anvil-impact.png",
            Step::Weld => "icons/delapouite/flint-spark.png",
            Step::Swage => "icons/delapouite/armor-punch.png",
            Step::Raise => "icons/delapouite/stake-hammer.png",
            Step::Draw => "icons/delapouite/wire-coil.png",
            Step::WeaveMail => "icons/willdabeast/chain-mail.png",
            Step::Harden => "icons/delapouite/steam.png",
            Step::Sharpen => "icons/delapouite/stone-wheel.png",
            Step::Finish => "icons/lorc/crystal-shine.png",
            Step::Fit => "icons/delapouite/clamp.png",
            Step::Found => "icons/delapouite/pouring-pot.png",
        };
        Self(Step::ALL.map(|step| assets.load(path(step))).to_vec())
    }
}

impl StepIcons {
    pub(super) fn of(&self, step: Step) -> Handle<Image> {
        self.0[step.index()].clone()
    }
}

/// A step as drawn: its tool's picture or its icon, `edge` (red when its
/// tools aren't to hand, else the quality of the poorest used) and `tip`.
pub(super) fn step_look(step: Step, icons: &StepIcons, edge: ToolEdge, tip: String) -> ToolLook {
    let item = step_item(step);
    ToolLook {
        icon: match item {
            Some(_) => Handle::default(),
            None => icons.of(step),
        },
        item,
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// The general sub-skill of `step` not known yet, if any: learnt on first
/// carrying all its tools.
fn unknown_skill(step: Step, skills: &Skills) -> Option<&'static str> {
    let known = |path: &str| SkillId::find(path).is_some_and(|id| skills.knows(id));
    let unknown = step.skills().iter().find(|path| !known(path))?;
    Some(SkillId::find(unknown).map_or("it", SkillId::name))
}

/// Why a step can't be chosen now, if it can't: one of its sub-skills not
/// known yet.
pub(super) fn locked_why(step: Step, skills: &Skills) -> Option<String> {
    let skill = unknown_skill(step, skills)?;
    Some(format!(
        "{} (not known yet, carry its tools to learn {skill})",
        step.name()
    ))
}

/// A locked step: pale, its tip saying why, then what it does.
pub(super) fn locked_look(step: Step, why: &str, icons: &StepIcons, lang: &Lang) -> ToolLook {
    let tip = tool_tip(why, does_id(step), lang);
    ToolLook {
        locked: true,
        ..step_look(step, icons, ToolEdge::PLAIN, tip)
    }
}

/// The quality a step would work at, as the rules choose its tools
/// (`Inventory::smith_step`: the Forge's, else the best carried, else a
/// town's at Common; the poorest of its tools); `None` when one isn't to
/// hand.
pub(super) fn used_quality(step: Step, carried: &Inventory, smithy: &SmithyNow) -> Option<Quality> {
    let worked = carried.smith_step(step, &smithy.smithy())?;
    Some(worked.quality.unwrap_or(Quality::Common))
}

/// A step's name, with "(not to hand)" when its tools aren't.
pub(super) fn step_name(step: Step, quality: Option<Quality>) -> String {
    match quality {
        Some(_) => step.name().to_owned(),
        None => format!("{} (not to hand)", step.name()),
    }
}

/// A widget id for the debug API: `smithing/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
