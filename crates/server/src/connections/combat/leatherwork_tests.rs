//! Leatherwork through a connected client (leatherwork plan PR 5): a hide
//! put into a Tannery's Vat with what it takes of the bark, soaking on
//! world time and taken out as leather once ready; a pouch cut and sewn
//! from carried leather and thread with carried tools, practising their
//! sub-skills.

use shared::butchery::{ButcheredForm, Piece as Cut};
use shared::craft::Draft;
use shared::crafting_bench::{Craft, new_tool};
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Wood};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, RollRequest};
use shared::leatherwork::{CLICKING, LeatherJob, LeatherworkOrder, STITCHING, Tool, VatAsk};
use shared::material::Material as Leather;
use shared::protocol::ServerMessage;
use shared::protocol::{BenchAsk, BenchNews, ClientMessage, DevBench, Landed, Leathered};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;
use shared::stock::{Stock, StockForm, new_item};
use shared::tanning::{TANNING, wait_minutes};

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Ticks a tanning or a two-step making takes untrained, and a few more.
const TAN_TICKS: u64 = 30 * 20 + 2;
const POUCH_TICKS: u64 = 50 * 20 + 2;

fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
}

/// A client in an empty Dev Area, facing north from `(7, 11)`, with a
/// Tannery along `(6, 10)` to `(8, 10)` if `tannery`.
pub(super) fn in_a_workshop(tannery: bool) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    if tannery {
        let piece = Piece {
            at: (6, 10),
            size: (3, 1),
            facing: Side::South,
            material: Material::Wood(Wood::Oak),
            furniture: Furniture::CraftingBench {
                craft: Craft::Tannery,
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

fn practised(test: &TestClient, path: &str) -> bool {
    let skill = SkillId::find(path).unwrap();
    test.client.sheet.skills.practice(skill) > 0
}

/// The `Landed::Leatherwork` messages received since last asked, and the
/// hides told in a Vat.
fn landed(test: &mut TestClient) -> (Vec<(Leathered, u32)>, Option<usize>) {
    told(received(test))
}

/// The same, from `messages`.
fn told(messages: Vec<ServerMessage>) -> (Vec<(Leathered, u32)>, Option<usize>) {
    let mut made = Vec::new();
    let mut vat = None;
    for message in messages {
        match message {
            ServerMessage::AbilityLanded {
                landed: Landed::Leatherwork { made: what, left },
                ..
            } => made.push((what, left)),
            ServerMessage::Bench(BenchNews::Vat { hides, .. }) => vat = Some(hides.len()),
            _ => {}
        }
    }
    (made, vat)
}

fn cow_hide(grams: u32) -> Item {
    let mut item = Item::new(Id::for_test(80), ItemKind::AnimalPart);
    item.quality = Some(Quality::Common);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece: Cut::Hide,
        name: "hide".to_owned(),
        grams,
        coat: None,
    }));
    item
}

fn counted(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
    item
}

pub(super) fn stock(stock: Stock, material: Leather, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn tan(bench: Option<(i64, i64)>) -> LeatherworkOrder {
    LeatherworkOrder {
        steps: Vec::new(),
        job: LeatherJob::Tan {
            hide: Id::for_test(80),
            agents: vec![Id::for_test(81)],
            parchment: false,
        },
        bench,
        count: 1,
    }
}

#[test]
fn a_hide_soaks_in_the_vat_and_comes_out_leather() {
    let mut test = in_a_workshop(true);
    give(&mut test, cow_hide(2000));
    give(&mut test, counted(ItemKind::Tanbark, 6, 81));
    test.send(&[ClientMessage::Leatherwork(tan(Some((7, 10))))]);
    run(&mut test, TAN_TICKS, false);
    let (made, vat) = landed(&mut test);
    let [
        (
            Leathered::Soaking {
                tannage, spoilt, ..
            },
            0,
        ),
    ] = made[..]
    else {
        panic!("one tanning: {made:?}");
    };
    assert_eq!(tannage, Leather::Leather);
    assert!(!spoilt, "a Common hide with no skill is never spoilt");
    assert_eq!(vat, Some(1), "told what soaks");
    let inventory = &test.client.inventory;
    assert_eq!(
        inventory.count_of(ItemKind::AnimalPart),
        0,
        "the hide went in"
    );
    assert_eq!(
        inventory.count_of(ItemKind::Tanbark),
        2,
        "1 kg of bark taken"
    );
    assert!(practised(&test, TANNING));

    let take = VatAsk {
        bench: Some((7, 10)),
        take: true,
    };
    let (_, vat) = told(test.send(&[ClientMessage::Bench(BenchAsk::Vat(take))]));
    assert_eq!(vat, Some(1), "still soaking");
    assert_eq!(
        test.client.inventory.count_of(ItemKind::Leather),
        0,
        "not yet"
    );
    let later = test.world.minutes() + wait_minutes(Leather::Leather) as f64 + 1.0;
    test.world.set_time(Some(later), None);
    let (_, vat) = told(test.send(&[ClientMessage::Bench(BenchAsk::Vat(take))]));
    assert_eq!(vat, Some(0), "the Vat is empty again");
    assert!(test.client.inventory.count_of(ItemKind::Leather) > 0);
}

#[test]
fn tanning_needs_a_tannery() {
    let mut test = in_a_workshop(false);
    give(&mut test, cow_hide(2000));
    give(&mut test, counted(ItemKind::Tanbark, 6, 81));
    test.send(&[ClientMessage::Leatherwork(tan(Some((7, 10))))]);
    run(&mut test, TAN_TICKS, false);
    assert!(landed(&mut test).0.is_empty(), "never begun");
    assert_eq!(test.client.inventory.count_of(ItemKind::Tanbark), 6);
}

#[test]
fn a_pouch_is_cut_and_sewn_with_carried_tools() {
    let mut test = in_a_workshop(false);
    give(
        &mut test,
        new_tool(Id::for_test(90), ItemKind::RoundKnife, Quality::Common),
    );
    give(
        &mut test,
        new_tool(Id::for_test(91), ItemKind::Awl, Quality::Common),
    );
    give(&mut test, stock(Stock::Leather, Leather::Leather, 2000, 92));
    give(&mut test, stock(Stock::Thread, Leather::Linen, 200, 93));
    let order = LeatherworkOrder {
        steps: vec![Tool::RoundKnife, Tool::Awl],
        job: LeatherJob::Make {
            draft: Draft::new(ItemKind::Pouch, None, RollRequest::NONE),
            leather: vec![Id::for_test(92)],
            thread: Some(Id::for_test(93)),
            metal: Vec::new(),
            water: None,
            finish: None,
        },
        bench: None,
        count: 1,
    };
    test.send(&[ClientMessage::Leatherwork(order)]);
    run(&mut test, POUCH_TICKS, false);
    let (made, _) = landed(&mut test);
    assert!(
        matches!(
            made[..],
            [(
                Leathered::Made {
                    kind: ItemKind::Pouch,
                    ..
                } | Leathered::Failed,
                0
            )]
        ),
        "one run: {made:?}"
    );
    let leather = test.client.inventory.find(Id::for_test(92)).unwrap();
    assert!(leather.stock().unwrap().grams < 2000, "its leather cut off");
    assert!(practised(&test, CLICKING) && practised(&test, STITCHING));
}
