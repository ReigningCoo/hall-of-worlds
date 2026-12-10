//! The Learn Skills panel (owner's design, 2026-11-09, as accordions
//! 2026-12-09): every skill of the tree as nested accordions, as the Skills
//! tab shows them (circle, name, value; one row open at each level), with a
//! box at the left of each for its value as a whole percentage (0 forgets
//! it), for the character or another player targeted, and buttons for six
//! skills at random, forgetting them all, or setting them all to one value.

use bevy::prelude::*;
use shared::id::Id;
use shared::skill::{SkillId, Skills};

use crate::dom::Template;
use crate::html;
use crate::skills_page::SkillCircle;
use crate::widgets::UiId;

/// The panel's form, for the debug API.
pub(super) const FORM: &str = "debug.learn_skills";
/// The key its open rows are kept under, beside the Skills tab's.
pub(super) const OPEN_KEY: &str = "learn";

/// Whose skills the panel shows and changes, and what it was last told of them.
#[derive(Resource, Default)]
pub(in crate::debug_menu) struct LearnSkillsForm {
    /// The targeted player's, rather than the character's.
    pub(super) for_target: bool,
    /// Whose skills were last asked for (`None`: the character's), while open.
    pub(super) asked: Option<Option<Id>>,
    /// What the server said they are.
    pub(super) skills: Option<Skills>,
}

/// The panel's buttons, other than the skills'.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(in crate::debug_menu) enum LearnButton {
    You,
    Target,
    Random,
    Clear,
    SetAll,
}

/// A skill's value, as a whole percentage, set when the box is left.
#[derive(Component, Clone, Copy)]
pub(in crate::debug_menu) struct SkillBox(pub(super) SkillId);

/// The value Set All gives every skill.
#[derive(Component)]
pub(in crate::debug_menu) struct SetAllBox;

/// The list the rows are copied into, once it is built.
#[derive(Component)]
pub(in crate::debug_menu) struct LearnList;

/// The panel's contents, as markup. Each skill's row is a copy of `branch` or
/// `leaf` (`skills_page::fill_skill_row`), numbered by `SkillId::number`, with
/// its box in the summary's gutter.
pub(super) static LEARN_SKILLS: Template = html!(
    "debug_menu.learn_skills",
    r#"
<form id="debug.learn_skills">
  <panel id="panel" moveable>
    <span nowrap valign="middle">
      For
      <button id="you">You</button>
      <button id="target">Target</button>
    </span>
    <span nowrap valign="middle">
      <button id="random">Random</button>
      <button id="clear">Clear Skills</button>
      <input id="all" type="text" inputmode="numeric" width="56"/>
      %
      <button id="set_all">Set All</button>
    </span>
    <scroll id="scroll" width="560" max-height="60%" scrollbars="always"><div id="list"/></scroll>
    <template id="branch">
      <details id="row">
        <summary id="summary">
          <input id="box" gutter type="text" inputmode="numeric" width="56"/>
          <canvas id="icon" width="32" height="32"/>
          <span id="name" fills>.</span>
          <span id="value">.</span>
        </summary>
        <div id="kids"/>
      </details>
    </template>
    <template id="leaf">
      <details id="row">
        <summary id="summary">
          <input id="box" gutter type="text" inputmode="numeric" width="56"/>
          <canvas id="icon" width="32" height="32"/>
          <span id="name" fills>.</span>
          <span id="value">.</span>
          <span width="12"/>
        </summary>
      </details>
    </template>
  </panel>
</form>
"#
);

/// What a built part of the panel is known by, from its id.
pub(super) fn bind(bound: &mut EntityCommands, id: &UiId) {
    let number = id.index().and_then(|at| u16::try_from(at).ok());
    let skill = number.and_then(SkillId::from_number);
    match (id.parts().1, skill) {
        ("you", _) => bound.insert(LearnButton::You),
        ("target", _) => bound.insert(LearnButton::Target),
        ("random", _) => bound.insert(LearnButton::Random),
        ("clear", _) => bound.insert(LearnButton::Clear),
        ("set_all", _) => bound.insert(LearnButton::SetAll),
        ("all", _) => bound.insert(SetAllBox),
        ("list", _) => bound.insert(LearnList),
        ("box", Some(skill)) => bound.insert(SkillBox(skill)),
        ("icon", Some(skill)) => bound.insert(SkillCircle { skill, value: 0 }),
        _ => bound,
    };
}
