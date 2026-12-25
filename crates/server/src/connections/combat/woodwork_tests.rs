//! Woodworking through a connected client (woodwork plan PR 3): the order is
//! checked against what is carried, what lies in reach and the Workbench
//! faced, winds up, then uses its wood, gives what it made and the offcuts
//! as kindling, practises the sub-skills, and runs again while runs are
//! left; the Lathe only at a Workbench.

use shared::cask::Toast;
use shared::craft::Draft;
use shared::crafting_bench::{Craft, new_tool};
use shared::creature::CreatureKind;
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Wood};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemOrder, RollRequest, make_item};
use shared::material::Material as Timber;
use shared::protocol::{BenchAsk, ClientMessage, DevBench, Landed, ServerMessage, Woodworked};
use shared::rng::Seed;
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;
use shared::woodcutting::new_log;
use shared::woodwork::{
    Blank, SAWING, TURNING, Tool, WoodCut, WoodworkOrder, Work, new_wood_piece,
};

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Ticks a Saw or Lathe step takes untrained, and a few more.
const SLOW_TICKS: u64 = 30 * 20 + 2;

fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
}

/// A client in an empty Dev Area, facing north from `(7, 11)`, with a
/// Workbench along `(6, 10)` and `(7, 10)` if `bench`.
pub(super) fn in_a_workshop(bench: bool) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    if bench {
        let piece = Piece {
            at: (6, 10),
            size: (2, 1),
            facing: Side::South,
            material: Material::Wood(Wood::Oak),
            furniture: Furniture::CraftingBench {
                craft: Craft::Workbench,
            },
        };
        test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
            piece,
            tools: Vec::new(),
        }))]);
        crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    test.send(&[
        ClientMessage::DevTeleport { x: 7, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    received(&mut test);
    test
}

fn count_of(test: &TestClient, kind: ItemKind) -> u32 {
    test.client.inventory.count_of(kind)
}

fn practised(test: &TestClient, path: &str) -> bool {
    let skill = SkillId::find(path).unwrap();
    test.client.sheet.skills.practice(skill) > 0
}

/// The `Landed::Woodwork` messages received since last asked.
fn landed(test: &mut TestClient) -> Vec<(Woodworked, u32)> {
    let messages = received(test);
    let landed = messages.iter().filter_map(|message| match message {
        ServerMessage::AbilityLanded {
            landed: Landed::Woodwork { made, left },
            ..
        } => Some((*made, *left)),
        _ => None,
    });
    landed.collect()
}

/// A turned bowl from billet 91, at the Workbench if `bench`, `count` times.
fn bowl(bench: bool, count: u32) -> WoodworkOrder {
    WoodworkOrder {
        steps: vec![Tool::Lathe],
        work: Work::Make {
            draft: Draft::new(ItemKind::Bowl, None, RollRequest::NONE),
            parts: vec![Id::for_test(91)],
            metal: Vec::new(),
            finish: None,
            toast: Toast::Untoasted,
        },
        bench: bench.then_some((6, 10)),
        count,
    }
}

fn billet(grams: u32) -> Item {
    let cut = WoodCut {
        blank: Blank::Billet,
        green_day: None,
    };
    new_wood_piece(
        Timber::Oak,
        cut,
        grams,
        Quality::Common,
        Id::for_test(91),
        None,
    )
}

#[test]
fn a_log_lying_in_reach_is_sawn_into_boards() {
    let mut test = in_a_workshop(false);
    give(
        &mut test,
        new_tool(Id::for_test(92), ItemKind::Saw, Quality::Common),
    );
    let log = new_log(Timber::Oak, Id::for_test(90), None);
    crate::ground::put_down(&mut test.client, &mut test.world, log);
    let order = WoodworkOrder {
        steps: vec![Tool::Saw],
        work: Work::Process {
            input: Id::for_test(90),
            rive_into: Blank::Stave,
        },
        bench: None,
        count: 1,
    };
    test.send(&[ClientMessage::Woodwork(order)]);
    assert!(test.client.fight.pending.is_some(), "it winds up");
    run(&mut test, SLOW_TICKS, false);
    let landed = landed(&mut test);
    let [
        (
            Woodworked::Processed {
                blank,
                pieces,
                kindling,
            },
            0,
        ),
    ] = landed[..]
    else {
        panic!("{landed:?}");
    };
    assert_eq!(blank, Blank::Board);
    assert!(
        pieces > 0 && kindling > 0,
        "{pieces} boards, {kindling} kindling"
    );
    assert_eq!(count_of(&test, ItemKind::Kindling), kindling);
    assert!(practised(&test, SAWING));
    let lying = crate::ground::lying_stack(&test.client, &mut test.world, Id::for_test(90));
    assert!(lying.is_err(), "the log is used up");
}

#[test]
fn the_lathe_turns_a_bowl_only_at_a_workbench() {
    let mut test = in_a_workshop(false);
    give(&mut test, billet(1500));
    test.send(&[ClientMessage::Woodwork(bowl(false, 1))]);
    assert!(
        test.client.fight.pending.is_none(),
        "no Lathe away from one"
    );
    let mut test = in_a_workshop(true);
    give(&mut test, billet(1500));
    test.send(&[ClientMessage::Woodwork(bowl(true, 1))]);
    assert!(test.client.fight.pending.is_some(), "it winds up");
    run(&mut test, SLOW_TICKS, false);
    let landed = landed(&mut test);
    // Untrained, one step is certain: it never fails.
    let [(Woodworked::Made { kind, count, .. }, 0)] = landed[..] else {
        panic!("{landed:?}");
    };
    assert_eq!((kind, count), (ItemKind::Bowl, 1));
    assert_eq!(count_of(&test, ItemKind::Bowl), 1);
    assert!(practised(&test, TURNING));
    // What is left of the billet is still carried, smaller.
    let left = test
        .client
        .inventory
        .find(Id::for_test(91))
        .map(|piece| piece.stock().unwrap().grams);
    assert!(left.is_none_or(|grams| grams < 1500), "{left:?}");
}

#[test]
fn moving_calls_woodwork_off() {
    let mut test = in_a_workshop(true);
    give(&mut test, billet(5000));
    test.send(&[ClientMessage::Woodwork(bowl(true, 2))]);
    assert!(test.client.stop_collecting(test.world.action_clock.ticks()));
    assert!(test.client.woodwork.is_none(), "the runs left go too");
    run(&mut test, SLOW_TICKS, false);
    assert_eq!(count_of(&test, ItemKind::Bowl), 0);
}

/// A wooden Mallet, whichever roll of the kind is one.
fn mallet(id: u128) -> Item {
    let order = ItemOrder::plain(ItemKind::Hammer, Quality::Common);
    let mut inside = shared::id::stand_ins();
    (0..)
        .map(|seed| {
            let (id, seed) = (Id::for_test(id), Seed::new(seed));
            make_item(&order, CreatureKind::Human, id, seed, None, &mut inside)
        })
        .find(shared::woodwork::is_mallet)
        .unwrap()
}

/// A cask at a Workbench with a campfire beside it, from more staves than its
/// two boxes name, carried and lying: each used is taken once.
#[test]
fn a_cask_is_built_of_many_staves_at_a_workbench_by_a_fire() {
    let mut test = in_a_workshop(true);
    let kindling = shared::woodcutting::new_kindling(Timber::Oak, 5, Id::for_test(80), None);
    give(&mut test, kindling);
    (test.client.sheet.abilities).learn_from(&test.client.inventory);
    test.send(&[ClientMessage::Face(Heading::EAST)]);
    super::campfire_tests::make_campfire(&mut test);
    run(&mut test, shared::campfire::light_ticks() + 1, false);
    crate::sites::sync_campfires(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[ClientMessage::Face(Heading::NORTH)]);
    give(
        &mut test,
        new_tool(Id::for_test(92), ItemKind::Drawknife, Quality::Common),
    );
    give(&mut test, mallet(93));
    let cut = WoodCut {
        blank: Blank::Stave,
        green_day: None,
    };
    let stave = |n| {
        let id = Id::for_test(n);
        new_wood_piece(Timber::Oak, cut, 2000, Quality::Common, id, None)
    };
    for n in 100..104 {
        give(&mut test, stave(n));
    }
    for n in 104..110 {
        crate::ground::put_down(&mut test.client, &mut test.world, stave(n));
    }
    received(&mut test);
    let request = RollRequest {
        cask_size: Some(shared::cask::CaskSize::Pin),
        ..RollRequest::NONE
    };
    let order = WoodworkOrder {
        steps: vec![Tool::Drawknife, Tool::Mallet],
        work: Work::Make {
            draft: Draft::new(ItemKind::Cask, None, request),
            parts: vec![Id::for_test(100), Id::for_test(101)],
            metal: Vec::new(),
            finish: None,
            toast: Toast::Medium,
        },
        bench: Some((6, 10)),
        count: 1,
    };
    test.send(&[ClientMessage::Woodwork(order)]);
    assert!(test.client.fight.pending.is_some(), "it winds up");
    run(&mut test, 2 * SLOW_TICKS, false);
    assert_eq!(landed(&mut test).len(), 1);
    let grams = |item: &Item| item.stock().map_or(0, |stock| stock.grams);
    let carried = &test.client.inventory;
    let carried: u32 = (carried.items.iter())
        .flat_map(|placed| placed.item.members())
        .map(grams)
        .sum();
    let lying = crate::ground::all_lying(&test.client, &mut test.world);
    let left = carried + lying.iter().map(grams).sum::<u32>();
    // 8 kg and a quarter more, of the 20 kg there were.
    assert_eq!(left, 10_000);
}

/// A dozen arrows from the shaft named and more lying in reach.
#[test]
fn arrows_draw_on_shafts_lying_in_reach() {
    let mut test = in_a_workshop(false);
    for (id, kind) in [(92, ItemKind::Drawknife), (93, ItemKind::Chisel)] {
        give(&mut test, new_tool(Id::for_test(id), kind, Quality::Common));
    }
    let cut = WoodCut {
        blank: Blank::Shaft,
        green_day: None,
    };
    for n in 100..106 {
        let id = Id::for_test(n);
        let shaft = new_wood_piece(Timber::Ash, cut, 500, Quality::Common, id, None);
        crate::ground::put_down(&mut test.client, &mut test.world, shaft);
    }
    received(&mut test);
    let order = WoodworkOrder {
        steps: vec![Tool::Drawknife, Tool::Chisel],
        work: Work::Make {
            draft: Draft::new(ItemKind::Arrow, None, RollRequest::NONE),
            parts: vec![Id::for_test(100)],
            metal: Vec::new(),
            finish: None,
            toast: Toast::Untoasted,
        },
        bench: None,
        count: 1,
    };
    test.send(&[ClientMessage::Woodwork(order)]);
    assert!(test.client.fight.pending.is_some(), "it winds up");
    run(&mut test, 2 * SLOW_TICKS, false);
    assert_eq!(landed(&mut test).len(), 1);
    let lying = crate::ground::all_lying(&test.client, &mut test.world);
    let grams = |item: &Item| item.stock().map_or(0, |stock| stock.grams);
    let left: u32 = lying.iter().map(grams).sum();
    // More than the one shaft named went into them.
    assert!(left < 2500, "{left} g left");
}
