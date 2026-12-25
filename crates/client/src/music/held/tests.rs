use super::*;

#[test]
fn notes_are_held_until_let_go() {
    let mut held = Held::default();
    let (low, high) = (
        MusicEvent::note_on(2, 50, 45),
        MusicEvent::note_on(2, 57, 45),
    );
    for event in [MusicEvent::program(2, 19), low, high] {
        held.follow(&event);
    }
    assert_eq!(held.notes(), [low, high]);
    // Asked for again, it is held once.
    held.follow(&low);
    assert_eq!(held.notes(), [high, low]);
    held.follow(&MusicEvent::note_off(2, 50));
    // Another channel's.
    held.follow(&MusicEvent::note_off(0, 57));
    assert_eq!(held.notes(), [high]);
}

#[test]
fn every_note_of_a_channel_is_let_go_at_once() {
    let mut held = Held::default();
    let kept = MusicEvent::note_on(0, 62, 80);
    held.follow(&MusicEvent::note_on(2, 50, 45));
    held.follow(&kept);
    held.follow(&MusicEvent {
        channel: 2,
        command: 0xB0,
        data1: 123,
        data2: 0,
    });
    assert_eq!(held.notes(), [kept]);
}
