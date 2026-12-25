//! Sounds the server says the player heard but couldn't see made (sound
//! effects plan PR 3, `ServerMessage::Sound`): each class played by its
//! `heard.*` key (a server's or a mod's own key as it is), as loud as it was
//! heard, with its marker where it was made. What is in sight the client
//! plays itself, from what it sees.

use bevy::prelude::*;
use shared::noise::Loudness;
use shared::protocol::ServerMessage;
use shared::sound::{SoundClass, SoundNews, WORK_KEY};
use shared::spot::CELL_SPAN;

use crate::common::SoundCue;
use crate::connection::FromServer;

/// The key a sound heard of `class` plays by.
pub(super) fn heard_key(class: &SoundClass) -> String {
    let key = match class {
        SoundClass::Footsteps => "heard.step",
        SoundClass::Blow(Loudness::Silent) => "heard.blow.silent",
        SoundClass::Blow(Loudness::Quiet) => "heard.blow.quiet",
        SoundClass::Blow(Loudness::Ordinary) => "heard.blow.ordinary",
        SoundClass::Blow(Loudness::Loud) => "heard.blow.loud",
        SoundClass::Spell => "heard.spell",
        SoundClass::Door => "heard.door",
        SoundClass::DoorKicked => "heard.door.kicked",
        SoundClass::Call => "heard.call",
        SoundClass::Shot => "heard.shot",
        SoundClass::Impact => "heard.impact",
        SoundClass::Trap => "heard.trap",
        SoundClass::Key(key) => key,
    };
    key.to_owned()
}

/// The cue a sound heard plays as: none for a key that doesn't fit. Work has
/// no marker (`docs/context/design/looks-sound.md`).
pub(super) fn heard_cue(news: &SoundNews) -> Option<SoundCue> {
    if !news.class.is_fit() {
        return None;
    }
    let span = CELL_SPAN as f32;
    let at = Vec3::new(news.at.x as f32 / span, news.at.y as f32 / span, 0.0);
    let share = u32::from(news.loudness);
    let key = heard_key(&news.class);
    let mark = key != WORK_KEY;
    Some(SoundCue::heard(key, at, share).marked(mark))
}

/// Plays every sound the server says was heard.
pub(super) fn take_heard(
    mut from_server: MessageReader<FromServer>,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Sound(news) = message
            && let Some(cue) = heard_cue(news)
        {
            cues.write(cue);
        }
    }
}
