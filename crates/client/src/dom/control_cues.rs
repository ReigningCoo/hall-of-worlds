//! Sound hooks for controls: every use of one is a cue (`common::SoundCue`)
//! by what kind of control it was (`ui.press`, `ui.switch`, `ui.choice.tab`,
//! `ui.slide`, `ui.key`), so a bank can give each kind its own sound or one
//! for all (`ui`). `sfx` plays them.

use bevy::prelude::*;

use super::controls::{UiEvent, UiValue};
use super::parts::{ControlOf, Element};
use super::tag::Tag;
use crate::common::SoundCue;
use crate::widgets::UiId;

/// A slider dragged sounds at most this often, in seconds.
const SLIDE_EVERY: f64 = 0.08;

/// The key for a control used, by its value and element; none for what
/// sounds elsewhere (a panel or dialog closing) or not at all (typing).
pub(super) fn key_for(value: &UiValue, tag: Option<Tag>) -> Option<&'static str> {
    Some(match value {
        UiValue::Pressed => "ui.press",
        UiValue::Flag(_) if tag == Some(Tag::Details) => "ui.switch.details",
        UiValue::Flag(_) => "ui.switch",
        UiValue::Number(_) => "ui.slide",
        UiValue::Key(_) => "ui.key",
        UiValue::Choice { .. } => match tag {
            Some(Tag::TabBar) => "ui.choice.tab",
            Some(Tag::Select) => "ui.choice.select",
            Some(Tag::ToggleRow) => "ui.choice.toggle",
            Some(Tag::ColourPicker) => "ui.choice.colour",
            _ => "ui.choice",
        },
        UiValue::Text(_) | UiValue::Dismissed | UiValue::Closed => return None,
    })
}

/// Sends a cue for each control used.
pub(super) fn control_cues(
    mut events: MessageReader<UiEvent>,
    widgets: Query<(&UiId, &ControlOf)>,
    elements: Query<&Element>,
    time: Res<Time<Real>>,
    mut slid: Local<f64>,
    mut cues: MessageWriter<SoundCue>,
) {
    for event in events.read() {
        let tag = || {
            let mut found = widgets.iter().filter(|(id, _)| **id == event.id);
            let (_, ControlOf(element)) = found.next()?;
            elements.get(*element).ok().map(|element| element.tag)
        };
        let needs_tag = matches!(event.value, UiValue::Flag(_) | UiValue::Choice { .. });
        let Some(key) = key_for(&event.value, needs_tag.then(tag).flatten()) else {
            continue;
        };
        if key == "ui.slide" {
            let now = time.elapsed_secs_f64();
            if now - *slid < SLIDE_EVERY {
                continue;
            }
            *slid = now;
        }
        cues.write(SoundCue::plain(key));
    }
}

#[cfg(test)]
#[path = "control_cue_tests.rs"]
mod tests;
