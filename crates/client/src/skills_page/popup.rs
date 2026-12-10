//! A skill's popup: resting the pointer (or a finger) on a row's circle opens
//! a `hover` popup (`dom`), as items' and effects' do, saying its path, its
//! value, what a check with it counts, its practice and the attributes it
//! leans on. Its padlock keeps it open; otherwise it goes as hover popups do.

use bevy::prelude::*;
use shared::skill::SkillId;

use super::circle::SkillIcon;
use super::details::describe;
use crate::character::CharacterSheet;
use crate::dom::{Dom, HeldObject, Hit, KeptOpen, Popup, Template, UiEvent, UiValue, document};
use crate::html;
use crate::widgets::UiId;

const BOX: UiId = UiId::new("skill_popup", "box");
/// How long the pointer rests on a circle before its popup opens (real time),
/// as for items.
const REST: f32 = 0.15;
/// How far from the pointer the popup's corner goes.
const OFFSET: Vec2 = Vec2::new(16.0, 16.0);

pub(super) static SKILL_POPUP: Template = html!(
    "skill_popup",
    r#"
<form id="skill_popup">
  <popup id="box" hover>
    <p id="name" class="medium" margin-right="20">.</p>
    <p id="about" max-width="320">.</p>
  </popup>
</form>
"#
);

/// The popup open (about which skill, its document), and the circle the
/// pointer is resting on and since when.
#[derive(Resource, Default)]
pub(super) struct SkillPopup {
    open: Option<(SkillId, Entity)>,
    resting: Option<(SkillId, f32)>,
}

impl SkillPopup {
    fn close(&mut self, commands: &mut Commands) {
        if let Some((_, document)) = self.open.take() {
            commands.entity(document).try_despawn();
        }
    }
}

/// Despawns the popup when it says it closed.
pub(super) fn forget_closed(
    mut events: MessageReader<UiEvent>,
    mut popup: ResMut<SkillPopup>,
    mut commands: Commands,
) {
    for event in events.read() {
        if event.value == UiValue::Closed && event.id == BOX {
            popup.close(&mut commands);
        }
    }
}

/// Follows which circle the pointer is on: keeps its popup open, or opens one
/// once it has rested there, in place of one about another not locked.
#[allow(clippy::too_many_arguments)]
pub(super) fn follow_pointer(
    hit: Res<Hit>,
    icons: Query<&SkillIcon>,
    held: Res<HeldObject>,
    real: Res<Time<Real>>,
    locks: Query<(&Popup, &UiId)>,
    (mut popup, mut kept): (ResMut<SkillPopup>, ResMut<KeptOpen>),
    sheet: Res<CharacterSheet>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let pointed = hit.first(|entity| icons.get(entity).ok().map(|icon| icon.0));
    let Some(skill) = pointed.filter(|_| held.thing().is_none()) else {
        popup.resting = None;
        return;
    };
    if popup.open.is_some_and(|(open, _)| open == skill) {
        kept.0.push(BOX);
        popup.resting = None;
        return;
    }
    let now = real.elapsed_secs();
    let since = match popup.resting {
        Some((was, since)) if was == skill => since,
        _ => {
            popup.resting = Some((skill, now));
            now
        }
    };
    if now - since < REST {
        return;
    }
    popup.resting = None;
    let locked = locks.iter().any(|(it, id)| *id == BOX && it.locked);
    if popup.open.is_some() && locked {
        return;
    }
    popup.close(&mut commands);
    let document = commands.spawn(document(&SKILL_POPUP)).id();
    let at = (hit.at.unwrap_or_default() + OFFSET).round();
    dom.set("skill_popup/box", "left", &at.x.to_string());
    dom.set("skill_popup/box", "top", &at.y.to_string());
    dom.set_text("skill_popup/name", skill.name());
    dom.set_text("skill_popup/about", describe(&sheet.0.skills, skill));
    kept.0.push(BOX);
    popup.open = Some((skill, document));
}

/// Keeps what the open popup says up to date as the skill is practised.
pub(super) fn keep_up(
    popup: Res<SkillPopup>,
    sheet: Res<CharacterSheet>,
    mut said: Local<Option<(Entity, String)>>,
    mut dom: Dom,
) {
    let Some((skill, document)) = popup.open else {
        *said = None;
        return;
    };
    let words = describe(&sheet.0.skills, skill);
    if said.as_ref() != Some(&(document, words.clone())) {
        dom.set_text("skill_popup/about", words.clone());
        *said = Some((document, words));
    }
}

#[cfg(test)]
mod tests;
