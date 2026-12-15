use super::*;
use crate::common::{FabIcon, FabItem};

fn item(key: &str, slot: u16) -> FabItem {
    FabItem::new(key, FabIcon::Icon("x"), key, slot)
}

#[test]
fn the_first_ring_goes_by_slot_whatever_order_they_came_in() {
    let items = vec![
        item("examine", 900),
        item("walk", 100),
        item("mark", 500),
        item("mark.flag", 0).in_group("mark"),
    ];
    let ring = first_ring(&items);
    let keys: Vec<&str> = ring.items.iter().map(|&i| items[i].key.as_str()).collect();
    assert_eq!(keys, ["walk", "mark", "examine"]);
    assert_eq!(ring.angles.len(), 3);
    assert_eq!(ring.angles[0], 0.0);
    assert_eq!(ring.place_of(&items, "examine"), Some(2));
}

#[test]
fn the_first_ring_holds_twelve() {
    let items: Vec<FabItem> = (0..15).map(|i| item(&format!("i{i}"), i)).collect();
    assert_eq!(first_ring(&items).items.len(), 12);
}

#[test]
fn groups_open_their_own_items_from_their_angle() {
    let items = vec![
        item("mark", 500),
        item("mark.b", 2).in_group("mark"),
        item("mark.a", 1).in_group("mark"),
        item("walk", 100),
    ];
    assert!(is_group(&items, "mark"));
    assert!(!is_group(&items, "walk"));
    assert!(has_groups(&items));
    let ring = submenu(&items, "mark", 1.0);
    let keys: Vec<&str> = ring.items.iter().map(|&i| items[i].key.as_str()).collect();
    assert_eq!(keys, ["mark.a", "mark.b"]);
    assert_eq!(ring.angles[0], 1.0);
}
