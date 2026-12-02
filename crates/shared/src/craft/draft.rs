//! Drafts (owner): an item's design, like a recipe, kept in the recipe book
//! (`recipe::Own::Draft`): its kind, size and the options asked for
//! (`item_form::RollRequest`). Anyone may draft anything; skill counts when a
//! draft is used: each option a tool decides is a step, and steps beyond what
//! the craft's skill allows halve the chance, with a note, as Cooking's
//! beyond-skill recipes.

use serde::{Deserialize, Serialize};

use super::{CERTAIN, OptionTable, chance};
use crate::creature::Size;
use crate::item::ItemKind;
use crate::item_form::{Field, RollRequest, fields};

/// The most characters a draft's name may have, as a written formula's.
pub const MOST_DRAFT_NAME: usize = crate::recipe::MOST_NAME_CHARS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Draft {
    pub kind: ItemKind,
    /// `None` for whoever wears it; kinds without sizes ignore it.
    pub size: Option<Size>,
    /// The options asked for; the rest are rolled when finishing.
    pub request: RollRequest,
}

impl Draft {
    /// A draft of `kind`, asking only for the options it takes.
    pub fn new(kind: ItemKind, size: Option<Size>, request: RollRequest) -> Self {
        let takes = fields(kind);
        let request = (request.asked().into_iter())
            .filter(|field| !takes.contains(field))
            .fold(request, |request, field| request.without(field));
        Self {
            kind,
            size,
            request,
        }
    }

    /// Whether it asks only for options its kind takes, as one written in
    /// must (`RecipeAsk::WriteDraft`).
    pub fn fits(&self) -> bool {
        *self == Self::new(self.kind, self.size, self.request)
    }

    /// The options it asks for that its kind takes.
    pub fn asked(&self) -> Vec<Field> {
        let takes = fields(self.kind);
        (self.request.asked().into_iter())
            .filter(|field| takes.contains(field))
            .collect()
    }

    /// The steps it needs in a craft whose table is `table`: one for each
    /// distinct tool deciding an option asked for, and the finishing step.
    pub fn steps(&self, table: &OptionTable) -> u32 {
        let mut tools: Vec<ItemKind> = Vec::new();
        for tool in (self.asked().into_iter()).filter_map(|field| table.tool_for(self.kind, field))
        {
            if !tools.contains(&tool) {
                tools.push(tool);
            }
        }
        tools.len() as u32 + 1
    }

    /// Its chance for this craft's skill (`sums::chance`).
    pub fn chance(&self, table: &OptionTable, skill_percent: u32) -> u32 {
        chance(skill_percent, self.steps(table), 0)
    }

    /// Whether it is beyond this skill: its chance under 100% (the note).
    pub fn beyond_skill(&self, table: &OptionTable, skill_percent: u32) -> bool {
        self.chance(table, skill_percent) < CERTAIN
    }
}
