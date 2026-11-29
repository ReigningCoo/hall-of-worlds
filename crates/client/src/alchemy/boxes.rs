//! How an apparatus is drawn as a tool (`craft_panel`: an octagon of one
//! size with the apparatus's picture), the width of a step with its drop
//! spaces under it, and the panel's widget ids.

use shared::alchemy::Apparatus;
use shared::skill::SkillId;

use shared::lang::Lang;

use crate::craft_panel::{ToolLook, tool_tip};
use crate::widgets::{CELL, GRID_COLOUR, ToolEdge, UiId};

/// A step's column: its tool over two drop spaces side by side.
pub(super) const COLUMN: f32 = CELL * 2.0;

/// The panel's form, its ids' first part.
pub(super) const FORM: &str = "alchemy";

/// An apparatus as a tool: its picture, `edge` (red when not to hand or
/// past the steps allowed, else the quality of the one used) and `tip`.
pub(super) fn apparatus_look(apparatus: Apparatus, edge: ToolEdge, tip: String) -> ToolLook {
    ToolLook {
        item: apparatus.item(),
        colour: GRID_COLOUR,
        tip,
        edge: Some(edge),
        ..Default::default()
    }
}

/// What an apparatus does, as a message id in `craft.ftl`.
pub(super) fn does_id(apparatus: Apparatus) -> &'static str {
    match apparatus {
        Apparatus::Mortar => "apparatus-does-mortar",
        Apparatus::Retort => "apparatus-does-retort",
        Apparatus::Alembic => "apparatus-does-alembic",
        Apparatus::Crucible => "apparatus-does-crucible",
        Apparatus::Filter => "apparatus-does-filter",
        Apparatus::Pelican => "apparatus-does-pelican",
    }
}

/// An apparatus whose sub-skill is not known yet: pale, its tip naming the
/// skill carrying one first teaches, then what it does.
pub(super) fn locked_look(apparatus: Apparatus, lang: &Lang) -> ToolLook {
    let skill = SkillId::find(apparatus.sub_skill()).map_or("its", SkillId::name);
    let name = format!(
        "{} (not known yet, carry one to learn {skill})",
        apparatus.name()
    );
    let tip = tool_tip(&name, does_id(apparatus), lang);
    ToolLook {
        locked: true,
        ..apparatus_look(apparatus, ToolEdge::PLAIN, tip)
    }
}

/// A widget id for the debug API: `alchemy/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new(FORM, name).at(at)
}
