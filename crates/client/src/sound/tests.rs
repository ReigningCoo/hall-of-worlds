use super::volume::{channel_gains, gain, gains};
use crate::common::{AudioPrefs, SoundSwitches};

#[test]
fn gains_follow_the_percentages_squared() {
    assert_eq!(gain(0), 0.0);
    assert_eq!(gain(100), 1.0);
    assert_eq!(gain(50), 0.25);
    assert_eq!(gain(200), 1.0);
}

#[test]
fn music_plays_at_sixty_percent_by_default() {
    let (general, music) = gains(AudioPrefs::default(), SoundSwitches::default());
    assert_eq!(general, 1.0);
    assert!((music - 0.36).abs() < 1e-6);
}

#[test]
fn mutes_and_switches_silence() {
    let on = SoundSwitches::default();
    let muted = AudioPrefs {
        music_muted: true,
        ..AudioPrefs::default()
    };
    assert_eq!(gains(muted, on), (1.0, 0.0));
    let no_sound = SoundSwitches {
        sound: false,
        music: true,
    };
    assert_eq!(gains(AudioPrefs::default(), no_sound), (0.0, 0.0));
    let no_music = SoundSwitches {
        sound: true,
        music: false,
    };
    assert_eq!(gains(AudioPrefs::default(), no_music).1, 0.0);
}

#[test]
fn channels_follow_their_own_percentages_and_mutes() {
    let on = SoundSwitches::default();
    let prefs = AudioPrefs {
        effects: 100,
        ambience: 50,
        interface_muted: true,
        ..AudioPrefs::default()
    };
    let gains = channel_gains(prefs, on);
    assert_eq!(gains.effects, 1.0);
    assert_eq!(gains.ambience, 0.25);
    assert_eq!(gains.interface, 0.0);
}

#[test]
fn no_sound_silences_every_channel() {
    let off = SoundSwitches {
        sound: false,
        music: true,
    };
    let gains = channel_gains(AudioPrefs::default(), off);
    assert_eq!(
        (gains.effects, gains.ambience, gains.interface),
        (0.0, 0.0, 0.0)
    );
    // Music off leaves sound effects alone.
    let no_music = SoundSwitches {
        sound: true,
        music: false,
    };
    assert!(channel_gains(AudioPrefs::default(), no_music).interface > 0.0);
}
