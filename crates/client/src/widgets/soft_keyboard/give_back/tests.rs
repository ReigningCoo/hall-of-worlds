use super::*;

#[test]
fn the_keys_go_back_at_once_when_the_box_loses_the_keyboard() {
    let mut give = GiveBack::default();
    assert!(!give.now(true, true));
    assert!(give.now(false, true));
    assert!(!give.now(false, false));
}

#[test]
fn a_click_that_gives_no_box_the_keyboard_is_undone_soon() {
    let mut give = GiveBack::default();
    for _ in 0..GRACE {
        assert!(!give.now(false, true));
    }
    assert!(give.now(false, true));
}

#[test]
fn a_tap_the_game_hears_of_a_frame_late_keeps_the_keys() {
    let mut give = GiveBack::default();
    assert!(!give.now(false, true));
    for _ in 0..10 {
        assert!(!give.now(true, true));
    }
}
