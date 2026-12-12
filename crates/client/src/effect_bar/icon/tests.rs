use super::edge_and_inset;
use crate::widgets::ABILITY;

#[test]
fn an_action_bar_slot_keeps_its_old_edge_and_inset() {
    assert_eq!(edge_and_inset(ABILITY), (2.0, 4.0));
}

#[test]
fn small_icons_keep_an_edge() {
    assert_eq!(edge_and_inset(16.0), (1.0, 1.0));
}
