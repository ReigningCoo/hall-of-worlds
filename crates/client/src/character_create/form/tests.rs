use bevy::prelude::*;

use super::let_go;
use crate::widgets::TextFocus;

#[test]
fn the_name_box_lets_go_of_the_keyboard_and_no_other_box_does() {
    let mut world = World::new();
    let (name, chat) = (world.spawn_empty().id(), world.spawn_empty().id());
    let mut focus = TextFocus(Some(name));
    let_go(name, &mut focus);
    assert_eq!(focus.0, None);
    focus.0 = Some(chat);
    let_go(name, &mut focus);
    assert_eq!(focus.0, Some(chat));
}
