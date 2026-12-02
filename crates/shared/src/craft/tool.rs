//! One sub-skill per tool (owner): each craft lists its tools with the
//! sub-skill each practises and is checked by, as Alchemy's apparatus and
//! Cooking's kitchen tools have theirs.

use crate::herb::{cube_root, skill_percent, skill_value};
use crate::item::ItemKind;
use crate::skill::Skills;

/// A tool and the path of its sub-skill in the skill tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolSkill {
    pub tool: ItemKind,
    pub skill: &'static str,
}

impl ToolSkill {
    /// The sub-skill of `tool` in a craft's list, if it is one of its tools.
    pub fn of(list: &[ToolSkill], tool: ItemKind) -> Option<&'static str> {
        list.iter().find(|it| it.tool == tool).map(|it| it.skill)
    }
}

/// The ∛ of a sub-skill's percent (0 to 4), as `AlchemySkills::sub_root`:
/// what a step with that tool adds towards quality (`sums::skill_steps`).
pub fn sub_root(skills: &Skills, path: &str) -> u32 {
    cube_root(skill_percent(skill_value(skills, path)))
}
