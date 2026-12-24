//! Resetting a ring's gems from stacks through a connected client: one gem
//! and one ring go in, whatever else lies on them.

use shared::crafting_bench::Craft;
use shared::creature::{CreatureKind, Size};
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{Cut, ItemOrder, RollRequest, try_make_item};
use shared::jewellery::{JewelleryOrder, Row, Tool, settings_of, unset};
use shared::material::Material as Metal;
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::jewellery_tests::{at_a_bench, give};
use super::tests::run;
use crate::connections::tests::TestClient;

/// `count` alike in one stack, the bottom's id `id`, rolled from one seed.
fn stack(kind: ItemKind, request: RollRequest, size: Size, id: u128, count: u128) -> Item {
    let order = ItemOrder {
        size: Some(size),
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let one = |id| {
        let human = CreatureKind::Human;
        let ids = &mut stand_ins();
        try_make_item(&order, human, Id::for_test(id), Seed::new(7), None, ids).unwrap()
    };
    let mut bottom = one(id);
    unset(&mut bottom);
    for next in 1..count {
        let mut next = one(id + next);
        unset(&mut next);
        bottom.above.push(next);
    }
    bottom
}

/// Every one of `kind` carried, in stacks and settings alike.
fn all_of(test: &TestClient, kind: ItemKind) -> Vec<Id> {
    let mut ids = Vec::new();
    for placed in &test.client.inventory.items {
        for one in placed.item.members() {
            ids.extend((one.kind == kind).then_some(one.id));
            let set = settings_of(one).unwrap_or_default().iter();
            for gem in set.filter_map(|setting| setting.gem.as_ref()) {
                ids.extend(
                    (gem.kind == kind)
                        .then(|| gem.members().map(|g| g.id))
                        .into_iter()
                        .flatten(),
                );
            }
        }
    }
    ids.sort();
    ids
}

/// Resets the ring `top` with `gems` until it is done.
fn reset(test: &mut TestClient, top: u128, gems: &[u128]) {
    let order = JewelleryOrder {
        steps: vec![(Tool::Burnisher, Row::Top)],
        draft: None,
        top: Some(Id::for_test(top)),
        bottom: None,
        gems: gems.iter().map(|&id| Id::for_test(id)).collect(),
        abrasive: None,
        cut: None,
        potion: None,
        bench: Some((7, 10)),
        count: 1,
    };
    let before = format!("{:?}", test.client.inventory);
    for _ in 0..40 {
        test.send(&[ClientMessage::Jewellery(order.clone())]);
        run(test, 90 * 20, false);
        if format!("{:?}", test.client.inventory) != before {
            return;
        }
    }
    panic!("never reset");
}

#[test]
fn one_gem_and_one_ring_of_a_stack_are_used() {
    let mut test = at_a_bench(Craft::JewellersBench, &[ItemKind::Burnisher]);
    test.client.inventory.items.clear();
    let ring = RollRequest {
        settings: Some(2),
        gem_material: Some(Metal::Garnet),
        ..RollRequest::NONE
    };
    let gem = RollRequest {
        gem_material: Some(Metal::Topaz),
        gem_cut: Some(Cut::Round),
        ..RollRequest::NONE
    };
    give(&mut test, stack(ItemKind::Ring, ring, Size::Medium, 20, 3));
    give(&mut test, stack(ItemKind::Gem, gem, Size::Tiny, 30, 5));
    let (rings, gems) = (all_of(&test, ItemKind::Ring), all_of(&test, ItemKind::Gem));
    assert_eq!((rings.len(), gems.len()), (3, 5));
    reset(&mut test, 20, &[30]);
    let set = (test.client.inventory.items.iter())
        .flat_map(|placed| placed.item.members())
        .flat_map(|one| settings_of(one).unwrap_or_default())
        .filter_map(|setting| setting.gem.as_ref());
    assert_eq!(set.map(Item::count).collect::<Vec<_>>(), [1]);
    assert_eq!(all_of(&test, ItemKind::Ring), rings, "each ring once");
    assert_eq!(all_of(&test, ItemKind::Gem), gems, "each gem once");
}
