use super::super::bank::{BankEntry, resolve};
use super::*;

fn source(bytes: &[u8]) -> AudioSource {
    AudioSource {
        bytes: bytes.into(),
    }
}

#[test]
fn only_audio_the_game_can_play_is_kept() {
    let click = include_bytes!("../../../assets/sounds/ui/bong_001.ogg");
    assert_eq!(plays(&source(click)), Ok(()));
    assert!(plays(&source(b"")).is_err());
    assert!(plays(&source(b"not a sound at all")).is_err());
    // Cut short in its headers.
    assert!(plays(&source(&click[..40])).is_err());
}

#[test]
fn a_file_left_out_leaves_its_keys_to_the_others_and_their_parents() {
    let mut sounds = Sounds::default();
    for (key, files) in [
        ("step", vec!["step.ogg"]),
        ("step.snow", vec!["bad.ogg"]),
        ("step.wood", vec!["bad.ogg", "wood.ogg"]),
    ] {
        let files = files.into_iter().map(str::to_owned).collect();
        let entry = BankEntry { files, ..default() };
        sounds.bank.sounds.insert(key.to_owned(), entry);
    }
    sounds.leave_out("bad.ogg", "it isn't there");
    let found = |key: &str| resolve(&sounds.bank, key).map(|(key, _)| key.to_owned());
    assert_eq!(found("step.snow").as_deref(), Some("step"));
    assert_eq!(found("step.wood").as_deref(), Some("step.wood"));
    assert_eq!(sounds.bank.sounds["step.wood"].files, ["wood.ogg"]);
}
