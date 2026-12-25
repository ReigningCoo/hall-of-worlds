use bevy::prelude::*;
use shared::noise::Loudness;
use shared::sound::{MOST_KEY, SoundClass, SoundNews, WORK_KEY};
use shared::spot::Spot;

use super::heard::{heard_cue, heard_key};

fn news(class: SoundClass) -> SoundNews {
    SoundNews {
        class,
        at: Spot::middle_of((4, 6)),
        loudness: 400,
    }
}

#[test]
fn classes_play_by_their_heard_keys_and_keys_as_they_are() {
    assert_eq!(heard_key(&SoundClass::Door), "heard.door");
    assert_eq!(heard_key(&SoundClass::DoorKicked), "heard.door.kicked");
    assert_eq!(
        heard_key(&SoundClass::Blow(Loudness::Loud)),
        "heard.blow.loud"
    );
    assert_eq!(heard_key(&SoundClass::Call), "heard.call");
    assert_eq!(heard_key(&SoundClass::Key("bell.big".into())), "bell.big");
}

#[test]
fn a_sound_heard_plays_where_it_was_made_as_loud_as_heard_and_marked() {
    let cue = heard_cue(&news(SoundClass::Door)).unwrap();
    assert_eq!(cue.key, "heard.door");
    assert_eq!(cue.at, Some(Vec3::new(4.0, 6.0, 0.0)));
    assert_eq!(cue.heard, Some(400));
    assert!(cue.mark);
}

#[test]
fn work_heard_has_no_marker() {
    let cue = heard_cue(&news(SoundClass::Key(WORK_KEY.into()))).unwrap();
    assert_eq!(cue.key, "heard.work");
    assert!(!cue.mark);
}

#[test]
fn a_key_too_long_is_left_out() {
    let long = SoundClass::Key("a".repeat(MOST_KEY + 1));
    assert!(heard_cue(&news(long)).is_none());
    assert!(heard_cue(&news(SoundClass::Key(String::new()))).is_none());
}
