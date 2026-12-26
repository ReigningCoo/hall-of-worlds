use super::*;

const PLAYING: Now = Now {
    playing: true,
    choosing: false,
    to_choose: false,
    over: false,
};

#[test]
fn the_startup_menu_is_the_front() {
    let menu = Now {
        playing: false,
        ..PLAYING
    };
    assert!(at_front(menu, false, false));
}

#[test]
fn continue_leaves_it_at_once() {
    assert!(!at_front(PLAYING, true, false));
}

#[test]
fn characters_keeps_it_until_one_is_chosen() {
    let connecting = Now {
        to_choose: true,
        ..PLAYING
    };
    let choosing = Now {
        choosing: true,
        ..connecting
    };
    assert!(at_front(connecting, true, false));
    assert!(at_front(choosing, true, false));
    // Chosen: the screen has just gone, and it doesn't come back.
    assert!(!at_front(connecting, true, true));
    assert!(!at_front(connecting, false, false));
}

#[test]
fn a_first_character_brings_it_back() {
    let making = Now {
        choosing: true,
        ..PLAYING
    };
    assert!(at_front(making, false, false));
}
