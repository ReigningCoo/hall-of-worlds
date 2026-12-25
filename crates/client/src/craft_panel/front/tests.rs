use super::*;

/// The frames until they come in front, if they do within ten.
fn frames(opened: &mut Opened) -> Option<usize> {
    (1..10).find(|_| opened.due())
}

#[test]
fn they_come_in_front_a_few_frames_after_any_opens() {
    let mut opened = Opened::default();
    assert_eq!(frames(&mut opened), None);
    opened.built("smithing");
    assert_eq!(frames(&mut opened), Some(usize::from(FRONT_AFTER)));
    assert_eq!(frames(&mut opened), None, "once");
    opened.built("inventory");
    assert_eq!(frames(&mut opened), Some(usize::from(FRONT_AFTER)));
    opened.built("chat");
    assert_eq!(frames(&mut opened), None);
}

#[test]
fn the_last_opened_is_the_foremost() {
    let mut opened = Opened::default();
    for form in ["smithing", "alchemy", "smithing"] {
        opened.built(form);
    }
    let order = opened.order.iter().map(|&craft| FORMS[craft]);
    assert!(order.eq(["alchemy", "smithing"]));
}
