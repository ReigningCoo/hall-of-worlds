use super::key_for;
use crate::dom::{Tag, UiValue};

#[test]
fn controls_sound_by_their_kind() {
    let choice = UiValue::Choice {
        index: 0,
        value: String::new(),
    };
    assert_eq!(key_for(&UiValue::Pressed, None), Some("ui.press"));
    assert_eq!(key_for(&choice, Some(Tag::TabBar)), Some("ui.choice.tab"));
    assert_eq!(key_for(&choice, None), Some("ui.choice"));
    let open = UiValue::Flag(true);
    assert_eq!(
        key_for(&open, Some(Tag::Details)),
        Some("ui.switch.details")
    );
    assert_eq!(key_for(&UiValue::Text("a".into()), None), None);
    assert_eq!(key_for(&UiValue::Closed, None), None);
}
