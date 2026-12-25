use shared::chest::{Chest, Wardrobe};
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Held, Material, Piece, Wood};
use shared::id::Id;
use shared::item::{Favour, Item, ItemKind, StackLimits};
use shared::protocol::{
    BenchAsk, BenchNews, ClientMessage, DevFurniture, PartMove, SeenBench, ServerMessage,
};
use shared::site::{DevArea, DevLayout, DevMobs};

use crate::connections::tests::TestClient;

fn oak(at: (i64, i64), size: (u8, u8), furniture: Furniture) -> Piece {
    Piece {
        at,
        size,
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

/// A chest on `(6, 10)` and `(7, 10)`, and a wardrobe on `(9, 10)`, both
/// facing south.
fn chest() -> Piece {
    let chest = Chest::Large;
    oak((6, 10), (2, 1), Furniture::Chest { chest })
}

fn wardrobe() -> Piece {
    let wardrobe = Wardrobe::Narrow;
    oak((9, 10), (1, 1), Furniture::Wardrobe { wardrobe })
}

/// Shares furniture and pieces with places, as the tick does: what was told,
/// and whether anything was refused.
fn share(test: &mut TestClient) -> (Vec<SeenBench>, bool) {
    let clients = std::slice::from_mut(&mut test.client);
    crate::sites::share_furniture(clients, &mut test.world);
    crate::sites::share_benches(std::slice::from_mut(&mut test.client), &mut test.world);
    let received: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    let refused = (received.iter())
        .any(|message| matches!(message, ServerMessage::Bench(BenchNews::Refused)));
    let told = received.into_iter().filter_map(|message| match message {
        ServerMessage::Bench(BenchNews::Tools(benches)) => Some(benches),
        _ => None,
    });
    (told.flatten().collect(), refused)
}

fn put(test: &mut TestClient, bench: (i64, i64), n: u128) -> (Vec<SeenBench>, bool) {
    let answered = test.send(&[ClientMessage::Bench(BenchAsk::Put {
        bench,
        on_top: false,
        item: Id::for_test(n),
    })]);
    let refused = (answered.iter())
        .any(|message| matches!(message, ServerMessage::Bench(BenchNews::Refused)));
    let (told, also) = share(test);
    (told, refused || also)
}

/// A client in reach of the chest and the wardrobe.
fn beside_them() -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    test.send(&[
        ClientMessage::DevFurniture(DevFurniture::Piece(chest())),
        ClientMessage::DevFurniture(DevFurniture::Piece(wardrobe())),
        ClientMessage::DevTeleport { x: 8, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    share(&mut test);
    test
}

#[test]
fn a_chest_keeps_anything_a_wardrobe_only_clothes() {
    let mut test = beside_them();
    let visit = test.client.visit.as_ref().unwrap();
    let (id, index) = (visit.id, visit.index);
    // A cursed ring, not known to be.
    let ring = Item {
        favour: Some(Favour::Cursed),
        ..Item::new(Id::for_test(1), ItemKind::Ring)
    };
    let tunic = Item::new(Id::for_test(2), ItemKind::Tunic);
    let new_id = &mut shared::id::stand_ins();
    for item in [ring, tunic] {
        let given = (test.client.inventory).give(item, StackLimits::default(), new_id);
        assert!(given.is_ok());
    }

    let (_, refused) = put(&mut test, (9, 10), 1);
    assert!(refused, "a ring isn't clothes");
    assert!(test.client.inventory.find(Id::for_test(1)).is_some());

    let (told, refused) = put(&mut test, (7, 10), 1);
    assert!(!refused);
    let Some(Held::Store(stored)) = told.first().map(|seen| &seen.held) else {
        panic!("told of the chest: {told:?}");
    };
    let sent: Vec<_> = stored.items().collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].favour, None, "secrets hidden");
    let kept = &test.world.site(id).levels[&index].stores[&(6, 10)];
    assert_eq!(kept.items().next().unwrap().favour, Some(Favour::Cursed));
    assert!(test.client.inventory.find(Id::for_test(1)).is_none());

    let (told, refused) = put(&mut test, (9, 10), 2);
    assert!(!refused, "a tunic goes in a wardrobe");
    assert_eq!(told.len(), 1);
    let wardrobe = &test.world.site(id).levels[&index].stores[&(9, 10)];
    assert_eq!(wardrobe.items().count(), 1);

    test.send(&[ClientMessage::Bench(BenchAsk::Take {
        bench: (6, 10),
        on_top: false,
        item: Id::for_test(1),
    })]);
    share(&mut test);
    assert!(test.client.inventory.find(Id::for_test(1)).is_some());
    let kept = &test.world.site(id).levels[&index].stores[&(6, 10)];
    assert_eq!(kept.items().count(), 0);
}

/// How many of each thing lie in the chest, by id.
fn in_the_chest(test: &mut TestClient) -> Vec<(Id, u32)> {
    let visit = test.client.visit.as_ref().unwrap();
    let level = &test.world.site(visit.id).levels[&visit.index];
    let kept = level.stores.get(&(6, 10));
    let items = kept.into_iter().flat_map(|stored| stored.items());
    items.map(|item| (item.id, item.count())).collect()
}

fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    let given = (test.client.inventory).give(item, StackLimits::default(), new_id);
    assert!(given.is_ok());
}

#[test]
fn a_group_from_a_mixed_stack_goes_in_alone() {
    let mut test = beside_them();
    for n in 1..=4 {
        give(&mut test, Item::new(Id::for_test(n), ItemKind::Hat));
    }
    let stack = &mut test.client.inventory.items[0].item;
    let ids: Vec<Id> = stack.members().map(|hat| hat.id).collect();
    assert_eq!(ids.len(), 4, "one stack");
    // The second and the top one are known to be cursed.
    for above in [0, 2] {
        stack.above[above].favour = Some(Favour::Cursed);
        stack.above[above].known.favour = true;
    }
    // The plain two, by the lowest: never what lies above it.
    let plain = vec![ids[0], ids[2]];
    let put = |bench| ClientMessage::FromStack {
        stack: ids[0],
        items: plain.clone(),
        then: PartMove::PutOnBench {
            bench,
            on_top: false,
            item: ids[0],
        },
    };
    // Out of reach: the stack is whole again.
    test.send(&[put((40, 40))]);
    assert_eq!(test.client.inventory.items.len(), 1);
    assert_eq!(test.client.inventory.items[0].item.count(), 4);
    test.send(&[put((6, 10))]);
    let kept = in_the_chest(&mut test);
    assert_eq!(kept.iter().map(|(_, count)| count).sum::<u32>(), 2);
    // The cursed two are left, as one stack in their order.
    let left = &test.client.inventory.items;
    assert_eq!(left.len(), 1);
    let left: Vec<Id> = left[0].item.members().map(|hat| hat.id).collect();
    assert_eq!(left, [ids[1], ids[3]]);
}

#[test]
fn part_of_a_counted_stack_goes_in_with_a_new_id() {
    let mut test = beside_them();
    let mut coins = Item::new(Id::for_test(1), ItemKind::CopperCoin);
    coins.count = 30;
    give(&mut test, coins);
    let coins = test.client.inventory.items[0].item.id;
    let put = |bench, count| ClientMessage::PartOfStack {
        stack: coins,
        count,
        then: PartMove::PutOnBench {
            bench,
            on_top: false,
            item: Id::stand_in(1),
        },
    };
    let left = |test: &TestClient| test.client.inventory.count_of(ItemKind::CopperCoin);
    // A wardrobe takes no coins, and there are not 31.
    test.send(&[put((9, 10), 10), put((6, 10), 31)]);
    assert_eq!((left(&test), in_the_chest(&mut test).len()), (30, 0));
    assert_eq!(test.client.inventory.items.len(), 1);
    test.send(&[put((6, 10), 10)]);
    let kept = in_the_chest(&mut test);
    assert_eq!((left(&test), kept.len(), kept[0].1), (20, 1, 10));
    assert!(kept[0].0 != coins && !kept[0].0.is_stand_in());
}

#[test]
fn yeast_weakens_in_a_chest_as_on_the_ground() {
    use shared::item::Quality;
    use shared::yeast::{WEAKENS_EVERY, new_item};
    let clock = crate::quests::HeldClock::at(1_800_000_000);
    let mut test = beside_them();
    let yeast = Id::for_test(1);
    give(&mut test, new_item(Quality::Rare, yeast, None));
    let (_, refused) = put(&mut test, (6, 10), 1);
    assert!(!refused);
    clock.pass(i64::from(WEAKENS_EVERY));
    test.send(&[ClientMessage::Bench(BenchAsk::Take {
        bench: (6, 10),
        on_top: false,
        item: yeast,
    })]);
    let back = test.client.inventory.find(yeast).expect("carried again");
    assert_eq!(back.quality, Some(Quality::Uncommon));
    let form = back.yeast().expect("yeast");
    assert_eq!(form.lying_since, None, "on the player's clock again");
}

#[test]
fn a_chest_refuses_what_belongs_to_a_quest() {
    let mut test = beside_them();
    let quest = shared::quest::QuestId {
        town: shared::poi::ChunkPos { x: 1, y: 0 },
        slot: shared::quest::Slot::Feeder,
    };
    let ring = Item {
        quest: Some(quest),
        ..Item::new(Id::for_test(1), ItemKind::Ring)
    };
    give(&mut test, ring);
    let (_, refused) = put(&mut test, (6, 10), 1);
    assert!(refused);
    assert!(test.client.inventory.find(Id::for_test(1)).is_some());
    assert!(in_the_chest(&mut test).is_empty());
}
