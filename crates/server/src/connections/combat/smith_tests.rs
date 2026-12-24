//! Smithing through a connected client (smithing plan PR 3): a Forge lit
//! and fed with kindling as a hearth, an ingot shaped into a blank at it
//! (the rest of the ingot kept), the blank finished into its item, the
//! sub-skills practised; hot steps refused away from a lit forge.

use shared::ability::Ability;
use shared::campfire::feed_ticks;
use shared::craft::Draft;
use shared::crafting_bench::{Craft, new_tool};
use shared::creature::Size;
use shared::door::Side;
use shared::facing::Heading;
use shared::furniture::{Furniture, Material, Piece, Stone};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, Limits, RollRequest, give_commission};
use shared::material::Material as Metal;
use shared::protocol::{BenchAsk, ClientMessage, DevBench, Landed, ServerMessage, Smithed};
use shared::site::{DevArea, DevLayout, DevMobs};
use shared::skill::SkillId;
use shared::smithing::{
    Hilt, POWER, PRECISION, SMITHING, SmithWork, SmithingOrder, Step, WEAPONSMITHING,
};
use shared::stock::{Stock, StockForm, new_item};
use shared::woodcutting::new_kindling;

use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Long enough for any run here.
const RUN_TICKS: u64 = 4_000;

pub(super) fn give(test: &mut TestClient, item: Item) {
    let new_id = &mut shared::id::stand_ins();
    let given = test.client.inventory.give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
}

pub(super) fn tool(id: u128, kind: ItemKind) -> Item {
    new_tool(Id::for_test(id), kind, Quality::Common)
}

fn hammer() -> Item {
    let mut item = Item::new(Id::for_test(80), ItemKind::CopperCoin);
    assert!(give_commission(
        &mut item,
        "Hammer",
        Size::Medium,
        &Limits::NONE
    ));
    item
}

pub(super) fn ingot(metal: Metal, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: metal,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

/// A master smith in an empty Dev Area, facing north from `(7, 11)` at a
/// Forge along `(6, 10)` and `(7, 10)` with its anvil, slack tub and
/// grindstone (made by hand, so not always lit), carrying a hammer, tongs
/// and a piece of kindling.
pub(super) fn at_a_forge() -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevGenerateArea(DevArea {
        size: 32,
        layout: DevLayout::Empty,
        mobs: DevMobs::None,
        seed: 3,
    })]);
    let forge = Piece {
        at: (6, 10),
        size: (2, 1),
        facing: Side::South,
        material: Material::Stone(Stone::Granite),
        furniture: Furniture::CraftingBench {
            craft: Craft::Forge,
        },
    };
    let tools = [ItemKind::Anvil, ItemKind::SlackTub, ItemKind::Grindstone];
    let tools = tools.map(|kind| (kind, Quality::Common)).to_vec();
    test.send(&[ClientMessage::Bench(BenchAsk::Dev(DevBench {
        piece: forge,
        tools,
    }))]);
    crate::sites::share_furniture(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[
        ClientMessage::DevTeleport { x: 7, y: 11 },
        ClientMessage::Face(Heading::NORTH),
    ]);
    for item in [
        hammer(),
        tool(81, ItemKind::Tongs),
        new_kindling(Metal::Pine, 1, Id::for_test(5), None),
    ] {
        give(&mut test, item);
    }
    assert!((test.client.sheet.abilities).learn_from(&test.client.inventory));
    for path in [SMITHING, PRECISION, POWER, WEAPONSMITHING] {
        (test.client.sheet.skills).set_percent(SkillId::find(path).unwrap(), 100);
    }
    received(&mut test);
    test
}

/// Lights the forge faced with the kindling carried.
pub(super) fn light(test: &mut TestClient) {
    test.send(&[ClientMessage::UseAbility {
        ability: Ability::MakeCampfire,
        target: None,
    }]);
    run(test, feed_ticks() + 1, false);
    assert_eq!(test.client.inventory.count_of(ItemKind::Kindling), 0);
}

/// The `Landed::Smith` messages received since last asked.
fn landed(test: &mut TestClient) -> Vec<(Smithed, u32)> {
    let messages = received(test);
    let landed = messages.iter().filter_map(|message| match message {
        ServerMessage::AbilityLanded {
            landed: Landed::Smith { made, left },
            ..
        } => Some((*made, *left)),
        _ => None,
    });
    landed.collect()
}

fn practised(test: &TestClient, path: &str) -> u32 {
    let skill = SkillId::find(path).unwrap();
    test.client.sheet.skills.practice(skill)
}

pub(super) fn order(steps: &[Step], work: SmithWork) -> SmithingOrder {
    SmithingOrder {
        steps: steps.to_vec(),
        work,
        bench: Some((6, 10)),
        count: 1,
    }
}

fn sword() -> Draft {
    Draft::new(ItemKind::Longsword, None, RollRequest::NONE)
}

#[test]
fn a_lit_forge_shapes_an_ingot_into_a_blank_then_a_sword() {
    let mut test = at_a_forge();
    light(&mut test);
    give(&mut test, tool(63, ItemKind::SwageBlock));
    give(&mut test, tool(64, ItemKind::Vise));
    give(&mut test, ingot(Metal::Iron, 5000, 1));
    let power = practised(&test, POWER);
    let shape = SmithWork::Shape {
        ingot: Id::for_test(1),
        draft: sword(),
    };
    test.send(&[ClientMessage::Smith(order(
        &[Step::Forge, Step::Swage],
        shape,
    ))]);
    assert!(test.client.fight.pending.is_some(), "shaping");
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(
        matches!(
            made[..],
            [(
                Smithed::Made {
                    kind: ItemKind::WorkPiece,
                    ..
                },
                0
            )]
        ),
        "{made:?}"
    );
    let rest = test
        .client
        .inventory
        .find(Id::for_test(1))
        .expect("the rest kept");
    assert!(rest.stock().unwrap().grams < 5000);
    assert!(practised(&test, POWER) > power);
    assert!(
        practised(&test, WEAPONSMITHING) > 0,
        "the pattern's sub-skill"
    );

    let piece = (test.client.inventory.items.iter())
        .find(|placed| placed.item.kind == ItemKind::WorkPiece)
        .map(|placed| placed.item.id)
        .expect("the blank");
    // Hilted at Fit with an oak plank (smithing plan PR 7).
    let mut plank = ingot(Metal::Oak, 2000, 90);
    if let Some(ItemForm::Stock(form)) = &mut plank.form {
        form.stock = Stock::Plank;
    }
    give(&mut test, plank);
    let hilt = Hilt {
        wood: Some(Id::for_test(90)),
        leather: None,
        rivets: None,
    };
    let finish = SmithWork::Finish {
        piece,
        draft: sword(),
        quench: None,
        copy: None,
        hilt,
    };
    test.send(&[ClientMessage::Smith(order(
        &[Step::Sharpen, Step::Fit],
        finish,
    ))]);
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(
        matches!(
            made[..],
            [(
                Smithed::Made {
                    kind: ItemKind::Longsword,
                    ..
                },
                0
            )]
        ),
        "{made:?}"
    );
    assert_eq!(test.client.inventory.count_of(ItemKind::WorkPiece), 0);
    let sword = (test.client.inventory.items.iter())
        .find(|placed| placed.item.kind == ItemKind::Longsword)
        .expect("the sword");
    match &sword.item.form {
        Some(ItemForm::Blade(blade)) => assert_eq!(blade.handle_material, Metal::Oak),
        other => panic!("{other:?}"),
    }
    let plank = test.client.inventory.find(Id::for_test(90));
    assert!(plank.is_none_or(|plank| plank.stock().unwrap().grams < 2000));
}

#[test]
fn a_cold_forge_refuses_hot_steps() {
    let mut test = at_a_forge();
    give(&mut test, ingot(Metal::Iron, 400, 3));
    give(&mut test, ingot(Metal::Steel, 400, 4));
    let weld = SmithWork::Weld {
        a: Id::for_test(3),
        b: Id::for_test(4),
        folds: 1,
    };
    test.send(&[ClientMessage::Smith(order(&[Step::Weld], weld.clone()))]);
    assert!(test.client.fight.pending.is_none(), "unlit");
    light(&mut test);
    received(&mut test);
    test.send(&[ClientMessage::Smith(order(&[Step::Weld], weld))]);
    run(&mut test, RUN_TICKS, false);
    let made = landed(&mut test);
    assert!(
        matches!(
            made[..],
            [(
                Smithed::Made {
                    kind: ItemKind::Ingot,
                    ..
                },
                0
            )]
        ),
        "{made:?}"
    );
    let welded = (test.client.inventory.items.iter())
        .find_map(|placed| placed.item.stock().filter(|stock| stock.pattern.is_some()));
    assert_eq!(welded.map(|stock| stock.material), Some(Metal::Steel));
}
