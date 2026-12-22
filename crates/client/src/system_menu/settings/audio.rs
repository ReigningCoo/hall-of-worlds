//! Settings' Audio page: General, Music, Effects, Ambience and Interface
//! volumes, each a slider with a Mute
//! button drawn as a speaker, swapped for an Unmute button drawn as a
//! crossed-out speaker and pressed (`selected`) while muted (a button's
//! picture is fixed once built). Disabled, with a note saying why, while
//! `HOW_SOUND` or `HOW_MUSIC` turns sound off for this run. Below them the
//! Sound Markers dropdown (Off, Only Sneaking, On), usable with sound off.

use bevy::prelude::*;

use crate::common::{AudioPrefs, Preferences, SoundMarkers, SoundSwitches};
use crate::dom::{Dom, UiEvent, UiValue};

/// Why no sound plays this run, if none does.
fn sound_note() -> &'static str {
    if cfg!(debug_assertions) {
        "Sound is off in development builds unless HOW_SOUND is true."
    } else {
        "Sound is off for this run: HOW_SOUND is false."
    }
}

const MUSIC_NOTE: &str = "Music is off for this run: HOW_MUSIC is false.";

/// The note shown above the rows, if any.
pub(super) fn note(switches: SoundSwitches) -> Option<&'static str> {
    if !switches.sound {
        Some(sound_note())
    } else if !switches.music {
        Some(MUSIC_NOTE)
    } else {
        None
    }
}

/// One row: its name in ids, its percent, whether muted, whether usable.
fn show_row(dom: &mut Dom, row: &str, percent: u8, muted: bool, usable: bool) {
    let id = |part: &str| format!("settings.audio/{row}{part}");
    dom.set(&id(""), "value", &percent.to_string());
    dom.set_text(&id("_percent"), format!("{percent}%"));
    dom.set_flag(&id("_mute"), "hidden", muted);
    dom.set_flag(&id("_unmute"), "hidden", !muted);
    dom.set_flag(&id("_unmute"), "selected", muted);
    dom.set_flag(&id(""), "disabled", !usable);
    dom.set_flag(&id("_mute"), "disabled", !usable);
    dom.set_flag(&id("_unmute"), "disabled", !usable);
}

/// Shows the page as the preferences have it, when they change (and at the
/// start).
pub(in crate::system_menu) fn show_audio_page(
    preferences: Res<Preferences>,
    switches: Res<SoundSwitches>,
    mut dom: Dom,
    mut shown: Local<Option<(AudioPrefs, SoundSwitches)>>,
) {
    let now = (preferences.audio, *switches);
    if *shown == Some(now) {
        return;
    }
    *shown = Some(now);
    let (audio, switches) = now;
    match note(switches) {
        Some(words) => {
            dom.set_text("settings.audio/off_note", words);
            dom.set_flag("settings.audio/off_note", "hidden", false);
        }
        None => dom.set_flag("settings.audio/off_note", "hidden", true),
    }
    for (row, (percent, muted)) in ROWS.iter().zip(rows(&audio)) {
        let usable = match *row {
            "music" => switches.music_on(),
            _ => switches.sound,
        };
        show_row(&mut dom, row, percent, muted, usable);
    }
    dom.set(
        "settings.audio/markers",
        "value",
        markers_value(audio.markers),
    );
}

/// The Sound Markers dropdown's value for each choice.
fn markers_value(markers: SoundMarkers) -> &'static str {
    match markers {
        SoundMarkers::Off => "off",
        SoundMarkers::OnlySneaking => "sneaking",
        SoundMarkers::On => "on",
    }
}

/// The choice a Sound Markers value stands for.
fn markers_of(value: &str) -> Option<SoundMarkers> {
    Some(match value {
        "off" => SoundMarkers::Off,
        "sneaking" => SoundMarkers::OnlySneaking,
        "on" => SoundMarkers::On,
        _ => return None,
    })
}

/// Puts the page's choices into the preferences.
pub(in crate::system_menu) fn use_audio_page(
    mut events: MessageReader<UiEvent>,
    mut preferences: ResMut<Preferences>,
) {
    for event in events.read() {
        let mut audio = preferences.audio;
        let ("settings.audio", name) = event.id.parts() else {
            continue;
        };
        if let ("markers", UiValue::Choice { value, .. }) = (name, &event.value) {
            audio.markers = markers_of(value).unwrap_or(audio.markers);
        }
        let (row, part) = name.split_once('_').unwrap_or((name, ""));
        if let Some((percent, muted)) = row_mut(&mut audio, row) {
            match (part, &event.value) {
                ("", UiValue::Number(value)) => *percent = to_percent(*value),
                ("mute", UiValue::Pressed) => *muted = true,
                ("unmute", UiValue::Pressed) => *muted = false,
                _ => {}
            }
        }
        // Only a real change, so the preferences aren't saved for nothing.
        if preferences.audio != audio {
            preferences.audio = audio;
        }
    }
}

/// The rows, by their names in ids, in the page's order.
const ROWS: [&str; 5] = ["general", "music", "effects", "ambience", "interface"];

/// Each row's percent and mute, in `ROWS`' order.
fn rows(audio: &AudioPrefs) -> [(u8, bool); 5] {
    [
        (audio.general, audio.general_muted),
        (audio.music, audio.music_muted),
        (audio.effects, audio.effects_muted),
        (audio.ambience, audio.ambience_muted),
        (audio.interface, audio.interface_muted),
    ]
}

/// A row's percent and mute to change, by its name.
fn row_mut<'a>(audio: &'a mut AudioPrefs, row: &str) -> Option<(&'a mut u8, &'a mut bool)> {
    Some(match row {
        "general" => (&mut audio.general, &mut audio.general_muted),
        "music" => (&mut audio.music, &mut audio.music_muted),
        "effects" => (&mut audio.effects, &mut audio.effects_muted),
        "ambience" => (&mut audio.ambience, &mut audio.ambience_muted),
        "interface" => (&mut audio.interface, &mut audio.interface_muted),
        _ => return None,
    })
}

/// A slider's place as a whole percentage.
fn to_percent(value: f32) -> u8 {
    value.round().clamp(0.0, 100.0) as u8
}
