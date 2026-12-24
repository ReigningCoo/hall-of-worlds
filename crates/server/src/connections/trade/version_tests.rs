//! Locking in to a trade as it was last seen: whatever changes on either
//! side, or in anything offered, unlocks both and both are told, through the
//! real tick.

use shared::cask::{CaskForm, CaskSize};
use shared::id::Id;
use shared::item::{Holder, Item, ItemKind, Placed, Rotation, StackLimits};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::potion::{Liquid, Water};
use shared::protocol::{ClientMessage, TradeAsk};
use shared::trade::Refusal;
use shared::vessel::{VesselForm, VesselKind};

use super::deal_tests::{Two, ended, locks, offer, refused};

/// Both daggers offered and player 1 locked in, having seen them.
fn one_locked() -> Two {
    let mut two = Two::new();
    two.opened();
    two.send(0, offer(11));
    two.send(1, offer(12));
    two.tick();
    two.lock(1);
    let [first, _] = two.tick();
    assert_eq!(locks(&first), Some((false, true)));
    two
}

/// Player 0 carries `item` as well.
fn carrying(two: &mut Two, item: Item) {
    let client = &mut two.connections.clients[0];
    let new_id = &mut crate::ids::new_id;
    (client.inventory.give(item, StackLimits::NONE, new_id)).unwrap();
}

/// Player 0 offers `item`, both see it, and player `n` locks in.
fn offered_and_locked(two: &mut Two, item: u128, n: usize) {
    two.opened();
    two.send(0, offer(item));
    two.send(1, offer(12));
    two.tick();
    two.lock(n);
    let [first, _] = two.tick();
    assert_eq!(locks(&first), Some((n == 0, n == 1)));
}

/// Nothing has moved, and nobody is locked in.
fn still_open(two: &Two) {
    for n in 0..2 {
        assert!(two.client(n).trade.received().is_empty(), "nothing moved");
        let dealing = two.client(n).trade.dealing.as_ref().expect("still open");
        assert!(!dealing.side.locked, "player {n} is unlocked");
    }
}

#[test]
fn changing_ones_side_unlocks_the_other() {
    let gone = TradeAsk::Unsell {
        item: Id::for_test(11),
    };
    for change in [TradeAsk::Clear, gone] {
        let mut two = one_locked();
        two.send(0, change);
        let [first, second] = two.tick();
        assert_eq!(locks(&first), Some((false, false)));
        assert_eq!(locks(&second), Some((false, false)), "and both are told");
        still_open(&two);
    }
}

#[test]
fn a_change_and_locking_in_at_once_settles_nothing() {
    let mut two = one_locked();
    two.send(0, TradeAsk::Clear);
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(refused(&first), Some(Refusal::Changed));
    still_open(&two);
}

#[test]
fn emptying_an_offered_bag_unlocks_both() {
    for n in 0..2 {
        let mut two = Two::new();
        let mut pouch = Item::new(Id::for_test(20), ItemKind::Pouch);
        pouch.contents.push(Placed {
            item: Item {
                count: 100,
                ..Item::new(Id::for_test(21), ItemKind::GoldCoin)
            },
            x: 0,
            y: 0,
            rotation: Rotation::None,
        });
        carrying(&mut two, pouch);
        offered_and_locked(&mut two, 20, n);
        two.ends[0].send(&ClientMessage::MoveItem {
            item: Id::for_test(21),
            to: Holder::Inventory,
            x: 7,
            y: 0,
            rotation: Rotation::None,
        });
        let [_, second] = two.tick();
        assert_eq!(locks(&second), Some((false, false)), "told at once");
        still_open(&two);
    }
}

#[test]
fn emptying_an_offered_bag_and_locking_in_at_once_settles_nothing() {
    let mut two = Two::new();
    let mut cask = CaskForm::new(CaskSize::Pin, Material::Oak);
    cask.opened = true;
    let cask = Item {
        form: Some(ItemForm::Cask(cask)),
        ..Item::new(Id::for_test(21), ItemKind::Cask)
    };
    let skin = VesselForm::new(VesselKind::Waterskin).full_of(Liquid::Water(Water::Plain));
    let skin = Item {
        form: Some(ItemForm::Vessel(skin)),
        ..Item::new(Id::for_test(20), ItemKind::Vessel)
    };
    carrying(&mut two, cask);
    carrying(&mut two, skin);
    offered_and_locked(&mut two, 20, 1);
    // Poured out into the cask, then locked in, in one tick.
    two.ends[0].send(&ClientMessage::Pour {
        from: Id::for_test(20),
        into: Id::for_test(21),
    });
    two.lock(0);
    two.tick();
    let skin = two.client(0).inventory.find(Id::for_test(20)).unwrap();
    assert!(skin.vessel().unwrap().is_empty(), "it was poured out");
    still_open(&two);
}

#[test]
fn time_passing_leaves_both_locked() {
    let mut two = Two::new();
    offered_and_locked(&mut two, 11, 1);
    for _ in 0..100 {
        two.tick();
    }
    two.lock(0);
    let [first, _] = two.tick();
    assert_eq!(refused(&first), None::<Refusal>);
    assert!(ended(&first).is_some(), "both locked in settles");
}
