//! Selling while what is sold is stacked and sorted, part of a stack sold,
//! Cancel (`TradeAsk::Clear`) never refused (owner, 2026-12-17), and locked
//! items kept out (companions' home plan PR 2).

use shared::id::Id;
use shared::item::{Holder, Item, ItemKind, Placed, Rotation, StackLimits};
use shared::protocol::{ClientMessage, ServerMessage, TradeAsk, TradeEnd, TradeNews};
use shared::trade::{Refusal, Share};

use super::tests::at_a_shop;
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// A shop as `at_a_shop`'s, with room for any number of stones in a stack.
fn at_a_roomy_shop() -> (TestClient, Id) {
    let (mut test, with, _) = at_a_shop();
    test.world.stacks = StackLimits {
        grams_per_cell: 1_000_000,
        most: 99,
    };
    (test, with)
}

/// A stone put in the first free place, never stacked.
fn lay_stone(test: &mut TestClient) -> Id {
    let stone = Item::new(new_id(), ItemKind::Stone);
    let inventory = &mut test.client.inventory;
    let (x, y, rotation) = inventory
        .first_place_for_new(&stone, Holder::Inventory, Rotation::None)
        .expect("room for a stone");
    let id = stone.id;
    inventory.items.push(Placed {
        item: stone,
        x,
        y,
        rotation,
    });
    id
}

fn trade(ask: TradeAsk) -> ClientMessage {
    ClientMessage::Trade(ask)
}

fn sell(item: Id) -> ClientMessage {
    trade(TradeAsk::Sell { item, count: 1 })
}

fn refused(answers: &[ServerMessage]) -> Option<Refusal> {
    answers.iter().find_map(|answer| match answer {
        ServerMessage::Trade(TradeNews::Refused(why)) => Some(*why),
        _ => None,
    })
}

fn selling(test: &TestClient) -> Vec<Share> {
    test.client.trade.shop.as_ref().unwrap().selling.clone()
}

#[test]
fn what_is_sold_can_be_sorted_and_stacked_and_is_still_sold() {
    let (mut test, with) = at_a_roomy_shop();
    let (a, b) = (lay_stone(&mut test), lay_stone(&mut test));
    test.send(&[ClientMessage::OpenTrade { with }, sell(b)]);
    let answers = test.send(&[ClientMessage::SortGrid {
        holder: Holder::Inventory,
    }]);
    assert_eq!(refused(&answers), None);
    assert!(test.client.inventory.find(b).is_none(), "stacked on {a:?}");
    assert_eq!(selling(&test), [Share::one(b)]);
    let answers = test.send(&[trade(TradeAsk::Complete)]);
    assert!(
        answers.iter().any(|answer| matches!(
            answer,
            ServerMessage::Trade(TradeNews::Ended {
                why: TradeEnd::Completed { .. },
                ..
            })
        )),
        "completed: {answers:?}"
    );
    // Only the one sold went.
    assert!(test.client.inventory.member(b).is_none());
    assert_eq!(test.client.inventory.find(a).map(Item::count), Some(1));
}

#[test]
fn one_from_the_middle_of_a_stack_is_sold_alone() {
    let (mut test, with) = at_a_roomy_shop();
    let ids = [0; 3].map(|_| lay_stone(&mut test));
    test.send(&[ClientMessage::SortGrid {
        holder: Holder::Inventory,
    }]);
    assert_eq!(test.client.inventory.find(ids[0]).map(Item::count), Some(3));
    test.send(&[ClientMessage::OpenTrade { with }, sell(ids[1])]);
    test.send(&[trade(TradeAsk::Complete)]);
    let left = test.client.inventory.find(ids[0]).expect("the rest stay");
    let left: Vec<Id> = left.members().map(|one| one.id).collect();
    assert_eq!(left, [ids[0], ids[2]]);
}

#[test]
fn cancel_empties_the_trade_even_once_something_has_gone() {
    let (mut test, with) = at_a_roomy_shop();
    let stone = lay_stone(&mut test);
    let stock = super::tests::stock_in(&test.send(&[ClientMessage::OpenTrade { with }])).unwrap();
    test.send(&[
        sell(stone),
        trade(TradeAsk::Buy {
            item: stock[0].id,
            at: None,
        }),
    ]);
    // Gone behind the trade's back.
    test.client.inventory.hand_over(stone).unwrap();
    let answers = test.send(&[trade(TradeAsk::Clear)]);
    assert_eq!(refused(&answers), None);
    let shop = test.client.trade.shop.as_ref().expect("still open");
    assert!(shop.selling.is_empty() && shop.buying.is_empty());
}

fn lock(item: Id, locked: bool) -> ClientMessage {
    ClientMessage::LockItem { item, locked }
}

#[test]
fn a_locked_item_cant_be_sold_and_locking_takes_it_out() {
    let (mut test, with) = at_a_roomy_shop();
    let (a, b) = (lay_stone(&mut test), lay_stone(&mut test));
    test.send(&[ClientMessage::OpenTrade { with }, lock(a, true)]);
    assert!(test.client.inventory.find(a).unwrap().locked);
    assert_eq!(refused(&test.send(&[sell(a)])), Some(Refusal::Locked));
    test.send(&[sell(b)]);
    assert_eq!(selling(&test), [Share::one(b)]);
    test.send(&[lock(b, true)]);
    assert!(selling(&test).is_empty(), "locked, it dropped out");
    test.send(&[lock(b, false), sell(b)]);
    assert_eq!(selling(&test), [Share::one(b)]);
}

#[test]
fn something_cursed_put_on_since_it_was_sold_isnt_bought() {
    let (mut test, with) = at_a_roomy_shop();
    let ring = Item {
        favour: Some(shared::item::Favour::Cursed),
        ..Item::new(new_id(), ItemKind::Ring)
    };
    let id = ring.id;
    let limits = test.world.stacks;
    (test.client.inventory.give(ring, limits, &mut new_id)).unwrap();
    test.send(&[ClientMessage::OpenTrade { with }]);
    assert_eq!(refused(&test.send(&[sell(id)])), None);
    let items = &mut test.client.inventory.items;
    let at = items
        .iter()
        .position(|placed| placed.item.id == id)
        .unwrap();
    let ring = items.remove(at).item;
    test.client.inventory.worn.push(ring);
    let answers = test.send(&[trade(TradeAsk::Complete)]);
    assert_eq!(refused(&answers), Some(Refusal::NotForSale));
    assert!(test.client.inventory.is_worn(id), "it stays on");
}
