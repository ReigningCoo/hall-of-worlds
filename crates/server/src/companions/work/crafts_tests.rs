//! A hireling at the other crafts (companions' home plans PRs 12a and 12b):
//! shown its owner's order, it shaves its own billet standing in for its
//! owner's, and stops when it has none; it grinds its own herbs and oil at
//! Alchemy.

use shared::alchemy::{AlchemyOrder, OrderStep};
use shared::companion::{CompanionKind, CompanionNews, Task, Work, WorkStop, Worked};
use shared::crafting_bench::new_tool;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::potion::{BottleForm, Liquid, Oil};
use shared::protocol::Woodworked;
use shared::woodwork::{Blank, Tool, WoodCut, WoodworkOrder, Work as WoodWork, new_wood_piece};

use super::ask_work;
use super::tests::{hand, with, work_through};
use crate::connections::tests::TestClient;

/// An oak billet of so many grams.
fn billet(id: u128, grams: u32, quality: Quality) -> Item {
    let cut = WoodCut {
        blank: Blank::Billet,
        green_day: None,
    };
    new_wood_piece(Material::Oak, cut, grams, quality, Id::for_test(id), None)
}

/// Its owner carrying an oak billet (90), it kept at the inn with a
/// Drawknife.
fn at_the_inn() -> (TestClient, Id) {
    let (mut test, id) = with(CompanionKind::Hireling);
    test.client.companions.kept[0].save.at_inn = true;
    crate::companions::tests::kept(&mut test);
    let drawknife = new_tool(Id::for_test(92), ItemKind::Drawknife, Quality::Common);
    hand(&mut test, drawknife);
    let limits = StackLimits::NONE;
    let own = billet(90, 600, Quality::Common);
    (test
        .client
        .inventory
        .give(own, limits, &mut crate::ids::new_id))
    .expect("room");
    (test, id)
}

fn saw_it() -> Work {
    let order = WoodworkOrder {
        steps: vec![Tool::Drawknife],
        work: WoodWork::Process {
            input: Id::for_test(90),
            rive_into: Blank::Stave,
        },
        bench: None,
        count: 1,
    };
    Work {
        at: None,
        task: Task::Woodwork(Box::new(order)),
    }
}

#[test]
fn it_shaves_its_own_billet_for_its_owners() {
    let (mut test, id) = at_the_inn();
    hand(&mut test, billet(95, 900, Quality::Uncommon));
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, saw_it()), Ok(id));
    let news = work_through(&mut test);
    let sawn = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Woodworked(Woodworked::Processed { .. }),
                ..
            }
        )
    };
    assert!(news.iter().any(sawn), "{news:?}");
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    assert!(
        gear.find(Id::for_test(95)).is_none(),
        "its own billet shaved"
    );
    assert!(
        test.client.inventory.find(Id::for_test(90)).is_some(),
        "the owner's kept"
    );
}

#[test]
fn without_a_log_of_its_own_it_stops() {
    let (mut test, id) = at_the_inn();
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, saw_it()), Ok(id));
    let news = work_through(&mut test);
    let ran_out = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Stopped(WorkStop::RanOut),
                ..
            }
        )
    };
    assert!(news.iter().any(ran_out), "{news:?}");
    assert!(test.client.inventory.find(Id::for_test(90)).is_some());
}

fn oil(id: u128) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(
        Some(Liquid::Oil(Oil::Nut)),
        1,
    )));
    bottle
}

#[test]
fn at_alchemy_it_grinds_its_own_herbs_for_its_owners() {
    let (mut test, id) = with(CompanionKind::Hireling);
    test.client.companions.kept[0].save.at_inn = true;
    crate::companions::tests::kept(&mut test);
    let def = test.world.herbs.iter().next().unwrap().clone();
    let limits = StackLimits::NONE;
    for item in [
        shared::herb::new_item(&def, 3, Id::for_test(91), None),
        oil(92),
    ] {
        (test
            .client
            .inventory
            .give(item, limits, &mut crate::ids::new_id))
        .expect("room");
    }
    hand(
        &mut test,
        shared::herb::new_item(&def, 2, Id::for_test(95), None),
    );
    hand(&mut test, oil(96));
    hand(
        &mut test,
        Item::new(Id::for_test(97), ItemKind::MortarAndPestle),
    );
    let order = AlchemyOrder {
        bench: None,
        source: None,
        steps: vec![OrderStep::Mortar {
            herbs: vec![Id::for_test(91)],
            solvent: Some(Id::for_test(92)),
        }],
        count: 1,
    };
    let work = Work {
        at: None,
        task: Task::Alchemy(Box::new(order)),
    };
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, work), Ok(id));
    let news = work_through(&mut test);
    let ground = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Alchemised(_),
                ..
            }
        )
    };
    assert!(news.iter().any(ground), "{news:?}");
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    assert_eq!(
        gear.find(Id::for_test(95)).map(Item::count),
        Some(1),
        "one of its own"
    );
    let own = test
        .client
        .inventory
        .find(Id::for_test(91))
        .map(Item::count);
    assert_eq!(own, Some(3), "the owner's untouched");
}
