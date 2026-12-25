//! What Learn Skills does: asking the server for whose skills it shows, sending
//! each change, and showing what it was told (its rows: `learn_skills_rows`).

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ClientMessage, DevSkills, ServerMessage};
use shared::sheet::Feeling;
use shared::skill::{SkillId, Skills};

use super::super::actions::DebugAction;
use super::OpenPanels;
use super::learn_skills::{LearnButton, LearnSkillsForm, SetAllBox, SkillBox};
use super::learn_skills_rows::{fill_rows, remember_open, show_values};
use crate::common::{DebugTools, Other, Target};
use crate::connection::{FromServer, ToServer};
use crate::widgets::{ButtonPressed, ButtonState, TextBox, TextFocus};
use shared::role::DebugTool;

/// Adds the panel's systems to the debug menu's plugin.
pub(in crate::debug_menu) fn add_learn_skills_panel(app: &mut App) {
    app.init_resource::<LearnSkillsForm>().add_systems(
        Update,
        (
            ask_skills,
            take_skills,
            press_learn_buttons,
            edit_skill_boxes,
            fill_rows,
            show_skills,
            show_values,
            remember_open,
        )
            .chain(),
    );
}

/// The targeted player, if one is in sight (mobs have no skills yet; other
/// players feel nothing).
fn targeted_player(target: &Target, others: &Query<&Other>) -> Option<Id> {
    let id = target.0?;
    let other = others.iter().find(|other| other.id == id)?;
    (other.feeling == Feeling::None).then_some(id)
}

/// Whose skills the panel is for now: `None` the character's; `Some(None)`
/// for the target with no player targeted.
fn whose(form: &LearnSkillsForm, target: &Target, others: &Query<&Other>) -> Option<Option<Id>> {
    if form.for_target {
        targeted_player(target, others).map(Some)
    } else {
        Some(None)
    }
}

/// Asks for the skills shown whenever the panel opens or whose they are changes.
fn ask_skills(
    open: Res<OpenPanels>,
    target: Res<Target>,
    others: Query<&Other>,
    mut form: ResMut<LearnSkillsForm>,
    mut to_server: MessageWriter<ToServer>,
) {
    if !open.is_open(DebugAction::LearnSkills) {
        if form.asked.is_some() {
            form.asked = None;
            form.skills = None;
        }
        return;
    }
    let who = whose(&form, &target, &others);
    // (With no one to show, there is nothing to ask either.)
    if form.asked == who && (who.is_some() || form.skills.is_none()) {
        return;
    }
    form.asked = who;
    form.skills = None;
    if let Some(who) = who {
        let change = DevSkills::Ask;
        to_server.write(ToServer(ClientMessage::DevSkills { who, change }));
    }
}

/// What the server says the skills are, for whoever the panel shows.
fn take_skills(mut from_server: MessageReader<FromServer>, mut form: ResMut<LearnSkillsForm>) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::DevSkillsOf { who, skills } = message
            && form.asked == Some(*who)
        {
            form.skills = Some(skills.clone());
        }
    }
}

/// Whose skills to show, and the changes the buttons make.
fn press_learn_buttons(
    mut pressed: MessageReader<ButtonPressed>,
    buttons: Query<&LearnButton>,
    set_all: Query<&TextBox, With<SetAllBox>>,
    mut form: ResMut<LearnSkillsForm>,
    mut to_server: MessageWriter<ToServer>,
) {
    for press in pressed.read() {
        let change = match buttons.get(press.0) {
            Ok(LearnButton::You) => {
                form.for_target = false;
                continue;
            }
            Ok(LearnButton::Target) => {
                form.for_target = true;
                continue;
            }
            Ok(LearnButton::Random) => DevSkills::LearnSome,
            Ok(LearnButton::Clear) => DevSkills::Clear,
            Ok(LearnButton::SetAll) => {
                let percent = set_all
                    .single()
                    .ok()
                    .and_then(|b| b.text.trim().parse().ok());
                let Some(percent) = percent else {
                    continue;
                };
                DevSkills::SetAll(percent)
            }
            Err(_) => continue,
        };
        if let Some(who) = form.asked {
            to_server.write(ToServer(ClientMessage::DevSkills { who, change }));
        }
    }
}

/// A skill's box, left with a number other than its value in it, sets that
/// skill to it: 0 forgets it, anything else learns it at that value.
fn edit_skill_boxes(
    focus: Res<TextFocus>,
    boxes: Query<(Entity, &TextBox, &SkillBox)>,
    form: Res<LearnSkillsForm>,
    mut had_focus: Local<Option<Entity>>,
    mut to_server: MessageWriter<ToServer>,
) {
    if *had_focus != focus.0
        && let Some((_, text_box, &SkillBox(skill))) =
            had_focus.and_then(|left| boxes.get(left).ok())
        && let (Ok(percent), Some(who), Some(skills)) = (
            text_box.text.trim().parse::<u32>(),
            form.asked,
            &form.skills,
        )
        && percent_shown(skills, skill) != percent.to_string()
        && (percent > 0 || skills.knows(skill))
    {
        let change = DevSkills::Set { skill, percent };
        to_server.write(ToServer(ClientMessage::DevSkills { who, change }));
    }
    *had_focus = focus.0;
}

/// What a skill's box shows: its whole percentage, or nothing if not known.
pub(super) fn percent_shown(skills: &Skills, skill: SkillId) -> String {
    match skills.knows(skill) {
        true => skills.percent(skill).to_string(),
        false => String::new(),
    }
}

/// Sets the buttons' states and writes each value in its box (but the one
/// being typed in).
#[allow(clippy::too_many_arguments)]
fn show_skills(
    form: Res<LearnSkillsForm>,
    tools: Res<DebugTools>,
    focus: Res<TextFocus>,
    target: Res<Target>,
    others: Query<&Other>,
    new: Query<(), Added<SkillBox>>,
    mut boxes: Query<(Entity, &SkillBox, &mut TextBox)>,
    mut buttons: Query<(&LearnButton, &mut ButtonState)>,
) {
    let can = tools.may(DebugTool::LearnSkills) && form.skills.is_some();
    for (button, mut state) in &mut buttons {
        let (usable, chosen) = match button {
            LearnButton::You => (true, !form.for_target),
            LearnButton::Target => (targeted_player(&target, &others).is_some(), form.for_target),
            _ => (can, false),
        };
        state.set_if_neq(match (usable, chosen) {
            (true, true) => ButtonState::Selected,
            (true, false) => ButtonState::Normal,
            (false, true) => ButtonState::DisabledSelected,
            (false, false) => ButtonState::Disabled,
        });
    }
    if !form.is_changed() && new.is_empty() {
        return;
    }
    for (entity, &SkillBox(skill), mut text_box) in &mut boxes {
        if focus.0 == Some(entity) {
            continue;
        }
        let shown = form
            .skills
            .as_ref()
            .map_or(String::new(), |s| percent_shown(s, skill));
        if text_box.text != shown {
            text_box.text = shown;
        }
    }
}
