//! The Sound Cues panel: a dropdown of every key the sound banks name, Play
//! sending it as a cue, and what the last cue resolved to.

use bevy::prelude::*;

use super::super::actions::DebugAction;
use super::OpenPanels;
use crate::common::SoundCue;
use crate::dom::{Dom, Template, UiEvent, UiValue};
use crate::html;
use crate::sfx::{SoundKeys, SoundLog};

/// The panel's form, for its ids.
pub(super) const FORM: &str = "debug.sound_cues";

/// The panel's contents, as markup: the keys are given by `show_sound_cues`.
pub(super) static SOUND_CUES: Template = html!(
    "debug_menu.sound_cues",
    r#"
<form id="debug.sound_cues">
  <panel id="panel" moveable>
    <span nowrap valign="middle">
      <select id="key" searchable width="340"><option>Key</option></select>
      <button id="play">Play</button>
    </span>
    <p id="last" width="460">.</p>
  </panel>
</form>
"#
);

/// The key chosen in the dropdown.
#[derive(Resource, Default)]
pub(in crate::debug_menu) struct ChosenKey(Option<usize>);

impl ChosenKey {
    /// Its place in the list: the first until one is chosen.
    fn at(&self) -> usize {
        self.0.unwrap_or_default()
    }
}

/// Choosing a key remembers it; Play sends it as a cue.
fn take_events(
    mut events: MessageReader<UiEvent>,
    mut chosen: ResMut<ChosenKey>,
    keys: Res<SoundKeys>,
    mut cues: MessageWriter<SoundCue>,
) {
    for event in events.read() {
        match (event.id.parts(), &event.value) {
            ((FORM, "key"), UiValue::Choice { index, .. }) => chosen.0 = Some(*index),
            ((FORM, "play"), UiValue::Pressed) => {
                if let Some(key) = keys.0.get(chosen.at()) {
                    cues.write(SoundCue::plain(key.clone()));
                }
            }
            _ => {}
        }
    }
}

/// Lists the keys on opening (and when the banks change), and says what the
/// last cue resolved to.
fn show_sound_cues(
    open: Res<OpenPanels>,
    chosen: Res<ChosenKey>,
    keys: Res<SoundKeys>,
    log: Res<SoundLog>,
    mut was: Local<Option<(usize, String)>>,
    mut dom: Dom,
) {
    if !open.is_open(DebugAction::SoundCues) {
        *was = None;
        return;
    }
    let last = match log.0.back() {
        Some(cue) => format!(
            "Last: {} → {} ({:?})",
            cue.key,
            cue.file
                .as_deref()
                .or(cue.resolved.as_deref())
                .unwrap_or("nothing"),
            cue.outcome
        ),
        None => match keys.0.is_empty() {
            true => "The banks name no keys yet.".to_owned(),
            false => "No cues yet.".to_owned(),
        },
    };
    let before = was.take();
    if before
        .as_ref()
        .is_none_or(|(count, _)| *count != keys.0.len())
        && !keys.0.is_empty()
    {
        let options = keys.0.iter().enumerate();
        dom.set_options(
            &format!("{FORM}/key"),
            options.map(|(at, key)| (at.to_string(), key.clone())),
        );
        // The list starts at its first key: back to the one Play would play.
        dom.set(&format!("{FORM}/key"), "value", &chosen.at().to_string());
    }
    if before.as_ref().is_none_or(|(_, words)| *words != last) {
        dom.set_text(&format!("{FORM}/last"), last.clone());
    }
    *was = Some((keys.0.len(), last));
}

/// Adds the panel's systems to the debug menu's plugin.
pub(in crate::debug_menu) fn add_sound_cues_panel(app: &mut App) {
    app.init_resource::<ChosenKey>()
        .add_systems(Update, (take_events, show_sound_cues).chain());
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_panel_is_good_markup() {
        super::SOUND_CUES.assert_good();
    }
}
