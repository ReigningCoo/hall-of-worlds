use super::*;

#[test]
fn the_keyboard_is_asked_for_when_that_changes_or_its_box_is_tapped_again() {
    assert_eq!(to_ask(false, false, false), None);
    assert_eq!(to_ask(false, true, true), Some(true));
    assert_eq!(to_ask(true, true, false), None);
    // The player may have put it away themselves.
    assert_eq!(to_ask(true, true, true), Some(true));
    assert_eq!(to_ask(true, false, true), Some(false));
    assert_eq!(to_ask(false, false, true), None);
}
