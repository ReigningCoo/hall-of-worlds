//! Tailoring through a connected client (tailoring plan PR 5): carried wool
//! carded and spun with carried tools, quicker at a Spinning Wheel with its
//! own tools; a tunic cut and sewn from carried cloth and thread, the rest
//! of the cloth kept; a Vat never begun with no fire.

use shared::craft::Draft;
use shared::crafting_bench::{Craft, new_tool};
use shared::door::Side;
use shared::dye::Tint;
use shared::facing::Heading;
use shared::fibre::Fibre;
use shared::furniture::{Furniture, Material, Piece, Wood};
use shared::herb::Rgb;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, RollRequest};
use shared::material::Material as Cloth;
use shared::potion::{BottleForm, Liquid};
use shared::protocol::{BenchAsk, ClientMessage, DevBench, Landed, ServerMessage, Tailored};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;
use shared::stock::{Stock, StockForm, new_item};
use shared::tailoring::{
    CARDING, CUTTING_OUT, ClothAsk, SEWING, SPINNING, TailorJob, TailoringOrder, Tool,
};

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Ticks carding and spinning take untrained (10 s and 30 s), at a
/// Spinning Wheel (10 s and 10 s), and cutting and sewing (10 s and 40 s);
/// a few more each.
const SPIN_TICKS: u64 = 40 * 20 + 2;
const WHEEL_TICKS: u64 = 20 * 20 + 2;
const TUNIC_TICKS: u64 = 50 * 20 + 2;

fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
}

/// A client in an empty Dev Area, facing north from `(7, 11)`, with a
/// Spinning Wheel at `(7, 10)` holding these tools if any.
pub(super) fn in_a_workshop(wheel: Option<Vec<(ItemKind, Quality)>>) -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    if let Some(tools) = wheel {
        let piece = Piece {
            at: (7, 10),
            size: (1, 1),
            facing: Side::South,
            material: Material::Wood(Wood::Oak),
            furniture: Furniture::CraftingBench {
                craft: Craft::SpinningWheel,
            },
        };
        test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
            piece,
            tools,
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

/// The `Landed::Tailor` messages received since last asked.
fn landed(test: &mut TestClient) -> Vec<(Tailored, u32)> {
    (received(test).into_iter())
        .filter_map(|message| match message {
            ServerMessage::AbilityLanded {
                landed: Landed::Tailor { made, left },
                ..
            } => Some((made, left)),
            _ => None,
        })
        .collect()
}

pub(super) fn stock(form: StockForm, id: u128) -> Item {
    new_item(form, Quality::Common, Id::for_test(id), None)
}

pub(super) fn plain(stock: Stock, material: Cloth, grams: u32) -> StockForm {
    StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    }
}

fn wool(id: u128) -> Item {
    let form = StockForm {
        source: Some(Fibre::SheepWool.key().to_owned()),
        ..plain(Stock::Fibre, Fibre::SheepWool.thread(), 1000)
    };
    stock(form, id)
}

fn process(steps: Vec<Tool>, inputs: Vec<Id>, dyes: Vec<(Id, u32)>, bench: bool) -> TailoringOrder {
    TailoringOrder {
        steps,
        job: TailorJob::Process {
            inputs,
            combed: false,
            cloth: ClothAsk::default(),
            dyes,
            water: None,
        },
        bench: bench.then_some((7, 10)),
        count: 1,
    }
}

/// Whether one run landed: made of `kind`, or failed.
fn made_one(made: &[(Tailored, u32)], kind: ItemKind) -> bool {
    match made {
        [(Tailored::Made { kind: made, .. }, 0)] => *made == kind,
        [(Tailored::Failed, 0)] => true,
        _ => false,
    }
}

#[test]
fn wool_is_carded_and_spun_with_carried_tools() {
    let mut test = in_a_workshop(None);
    give(
        &mut test,
        new_tool(Id::for_test(90), ItemKind::Cards, Quality::Common),
    );
    give(
        &mut test,
        new_tool(Id::for_test(91), ItemKind::Spindle, Quality::Common),
    );
    give(&mut test, wool(92));
    let order = process(
        vec![Tool::Cards, Tool::Spindle],
        vec![Id::for_test(92)],
        vec![],
        false,
    );
    test.send(&[ClientMessage::Tailor(order)]);
    run(&mut test, SPIN_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::Thread), "one run: {made:?}");
    assert!(
        test.client.inventory.find(Id::for_test(92)).is_none(),
        "the wool used"
    );
    assert!(practised(&test, CARDING) && practised(&test, SPINNING));
}

#[test]
fn a_spinning_wheel_lends_its_tools_and_spins_quicker() {
    let tools = vec![
        (ItemKind::Cards, Quality::Common),
        (ItemKind::Spindle, Quality::Common),
    ];
    let mut test = in_a_workshop(Some(tools));
    give(&mut test, wool(92));
    let order = process(
        vec![Tool::Cards, Tool::Spindle],
        vec![Id::for_test(92)],
        vec![],
        true,
    );
    test.send(&[ClientMessage::Tailor(order)]);
    run(&mut test, WHEEL_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::Thread), "one quick run: {made:?}");
}

#[test]
fn a_vat_needs_a_fire() {
    let mut test = in_a_workshop(None);
    give(
        &mut test,
        new_tool(Id::for_test(90), ItemKind::Vat, Quality::Common),
    );
    give(&mut test, wool(92));
    let tint = Tint {
        colour: Rgb(20, 20, 160),
        fixed: true,
    };
    let mut bottle = Item::new(Id::for_test(93), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(
        Some(Liquid::Dye(tint)),
        1,
    )));
    give(&mut test, bottle);
    let order = process(
        vec![Tool::Vat],
        vec![Id::for_test(92)],
        vec![(Id::for_test(93), 1)],
        false,
    );
    test.send(&[ClientMessage::Tailor(order)]);
    run(&mut test, 30 * 20 + 2, false);
    assert!(landed(&mut test).is_empty(), "never begun");
    assert!(
        test.client.inventory.find(Id::for_test(92)).is_some(),
        "the wool kept"
    );
}

#[test]
fn a_tunic_is_cut_and_sewn_from_carried_cloth() {
    let mut test = in_a_workshop(None);
    give(
        &mut test,
        new_tool(Id::for_test(90), ItemKind::Shears, Quality::Common),
    );
    give(
        &mut test,
        new_tool(Id::for_test(91), ItemKind::Needle, Quality::Common),
    );
    let cloth = StockForm {
        weave: Some(shared::clothing::Weave::Plain),
        ..plain(Stock::Cloth, Cloth::Wool, 5000)
    };
    give(&mut test, stock(cloth, 92));
    give(
        &mut test,
        stock(plain(Stock::Thread, Cloth::Linen, 200), 93),
    );
    let order = TailoringOrder {
        steps: vec![Tool::Shears, Tool::Needle],
        job: TailorJob::Make {
            fur: None,
            gold: None,
            draft: Draft::new(ItemKind::Tunic, None, RollRequest::NONE),
            cloth: vec![Id::for_test(92)],
            thread: Some(Id::for_test(93)),
            dyes: Vec::new(),
            potion: None,
        },
        bench: None,
        count: 1,
    };
    test.send(&[ClientMessage::Tailor(order)]);
    run(&mut test, TUNIC_TICKS, false);
    let made = landed(&mut test);
    assert!(made_one(&made, ItemKind::Tunic), "one run: {made:?}");
    let cloth = test.client.inventory.find(Id::for_test(92)).unwrap();
    assert!(cloth.stock().unwrap().grams < 5000, "its cloth cut off");
    let thread = test.client.inventory.find(Id::for_test(93)).unwrap();
    assert!(thread.stock().unwrap().grams < 200, "its thread used");
    assert!(practised(&test, CUTTING_OUT) && practised(&test, SEWING));
}
