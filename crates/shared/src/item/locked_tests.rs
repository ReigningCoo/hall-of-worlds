use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, Placed, Rotation};

fn carried(item: Item) -> Inventory {
    let mut inventory = Inventory::default();
    let (x, y, rotation) = inventory
        .first_place_for_new(&item, Holder::Inventory, Rotation::None)
        .expect("room");
    inventory
        .add(item, Holder::Inventory, x, y, rotation)
        .unwrap();
    inventory
}

#[test]
fn a_locked_item_is_found_inside_what_holds_it() {
    let mut pouch = Item::new(Id::for_test(1), ItemKind::Pouch);
    assert!(!pouch.holds_locked());
    let mut key = Item::new(Id::for_test(2), ItemKind::Key);
    key.locked = true;
    pouch.contents.push(Placed {
        item: key,
        x: 0,
        y: 0,
        rotation: Rotation::None,
    });
    assert!(pouch.holds_locked() && !pouch.locked);
}

#[test]
fn locking_takes_the_whole_stack_and_unlocking_undoes_it() {
    let mut knife = Item::new(Id::for_test(1), ItemKind::Knife);
    knife
        .above
        .push(Item::new(Id::for_test(2), ItemKind::Knife));
    let mut inventory = carried(knife);
    assert!(inventory.set_locked(Id::for_test(1), true));
    let stack = inventory.find(Id::for_test(1)).unwrap();
    assert!(stack.locked && stack.above.iter().all(|one| one.locked));
    assert!(!inventory.set_locked(Id::for_test(1), true), "no change");
    assert!(inventory.set_locked(Id::for_test(1), false));
    assert!(!inventory.find(Id::for_test(1)).unwrap().holds_locked());
    assert!(!inventory.set_locked(Id::for_test(9), true), "not carried");
}

#[test]
fn a_locked_item_never_stacks_with_an_unlocked_one() {
    let one = Item::new(Id::for_test(1), ItemKind::Knife);
    let mut two = Item::new(Id::for_test(2), ItemKind::Knife);
    assert!(one.looks_like(&two));
    two.locked = true;
    assert!(!one.looks_like(&two));
}
