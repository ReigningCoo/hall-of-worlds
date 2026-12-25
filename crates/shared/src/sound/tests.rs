use crate::creature::Acuity;
use crate::dungeon::{Cell, Level};
use crate::noise::{Loudness, Noise, Source};
use crate::spot::{CELL_SPAN, Spot};

use super::{LISTEN_CELLS, Listener, MOST_KEY, SoundClass, WORK_KEY, best_share, gather};

/// An open room 60 × 3 cells, its middle row y = 1.
fn room() -> Level {
    let mut level = Level::new(0, 0, 60, 3);
    for x in 0..60 {
        for y in 0..3 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn at(x: i64) -> Spot {
    Spot::middle_of((x, 1))
}

fn listener(x: i64, hearing: Acuity) -> Listener {
    Listener { at: at(x), hearing }
}

const EIGHT_CELLS: u32 = 8 * CELL_SPAN as u32;

#[test]
fn the_loudest_listener_decides() {
    let level = room();
    let far = [listener(20, Acuity::Normal)];
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &far), 0);
    let with_a_friend = [listener(20, Acuity::Normal), listener(2, Acuity::Normal)];
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &with_a_friend), 750);
    let keen = [listener(4, Acuity::Normal), listener(4, Acuity::Keen)];
    assert!(best_share(&level, at(0), EIGHT_CELLS, &keen) > 500);
    assert_eq!(best_share(&level, at(0), EIGHT_CELLS, &[]), 0);
}

#[test]
fn only_those_near_the_player_listen() {
    let me = listener(0, Acuity::Poor);
    let near = listener(LISTEN_CELLS, Acuity::Keen);
    let far = listener(LISTEN_CELLS + 1, Acuity::Keen);
    let all = gather(Some(me), [near, far]);
    assert_eq!(all, vec![me, near]);
    assert!(gather(None, [near]).is_empty());
}

#[test]
fn a_noise_has_its_class_and_a_blow_its_loudness() {
    let door = Noise::new(Source::Door, at(0));
    assert_eq!(SoundClass::of(&door), SoundClass::Door);
    let work = SoundClass::of(&Noise::new(Source::Work, at(0)));
    assert_eq!(work, SoundClass::Key(WORK_KEY.into()));
    assert!(work.is_fit());
    for loudness in [
        Loudness::Silent,
        Loudness::Quiet,
        Loudness::Ordinary,
        Loudness::Loud,
    ] {
        let blow = Noise::blow(at(0), loudness);
        assert_eq!(SoundClass::of(&blow), SoundClass::Blow(loudness));
    }
}

#[test]
fn keys_must_fit() {
    let bell = SoundClass::key("heard.bell");
    assert_eq!(bell, Some(SoundClass::Key("heard.bell".into())));
    assert_eq!(SoundClass::key(""), None);
    let long = "a".repeat(MOST_KEY + 1);
    assert_eq!(SoundClass::key(&long), None);
    assert!(SoundClass::key(&"a".repeat(MOST_KEY)).is_some());
    assert!(!SoundClass::Key(long).is_fit());
    assert!(SoundClass::Trap.is_fit());
}
