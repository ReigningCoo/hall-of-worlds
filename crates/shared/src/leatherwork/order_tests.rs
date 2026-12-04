//! An order checked against what is carried and where, how long a run
//! takes, and the sub-skills learned by carrying tools (leatherwork plan
//! PR 5).

use super::*;
use crate::butchery::{ButcheredForm, Piece};
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, MadeAt, Quality, StackLimits};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};
use crate::tanning::TanRefused;
use crate::world::WorldId;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn now() -> MadeAt {
    MadeAt {
        world: WorldId(uuid::Uuid::from_u128(1)),
        minute: 1_000,
    }
}

fn hide(made: Option<u64>) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::AnimalPart);
    item.quality = Some(Quality::Common);
    item.made_at = made.map(|minute| MadeAt { minute, ..now() });
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece: Piece::Hide,
        name: "hide".to_owned(),
        grams: 1000,
    }));
    item
}

fn bark() -> Item {
    let mut item = Item::new(Id::for_test(2), ItemKind::Tanbark);
    item.count = 4;
    item
}

fn stock(stock: Stock, material: Material, grams: u32, id: u128) -> Item {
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

fn tan() -> LeatherworkOrder {
    LeatherworkOrder {
        steps: Vec::new(),
        job: LeatherJob::Tan {
            hide: Id::for_test(1),
            agents: vec![Id::for_test(2)],
            parchment: false,
        },
        bench: None,
        count: 1,
    }
}

fn pouch() -> LeatherworkOrder {
    LeatherworkOrder {
        steps: vec![Tool::RoundKnife, Tool::Awl],
        job: LeatherJob::Make {
            draft: Draft::new(ItemKind::Pouch, None, RollRequest::NONE),
            leather: vec![Id::for_test(3)],
            thread: Some(Id::for_test(4)),
            metal: Vec::new(),
            water: None,
            finish: None,
        },
        bench: None,
        count: 1,
    }
}

fn pouch_makings() -> Vec<Item> {
    vec![
        stock(Stock::Leather, Material::Leather, 2000, 3),
        stock(Stock::Thread, Material::Linen, 100, 4),
    ]
}

#[test]
fn tanning_needs_a_tannery_with_room_and_a_fresh_hide() {
    let carried = carrying(vec![hide(None), bark()]);
    let skills = Skills::default();
    let mut shop = Leathershop::default();
    let check = |shop: &Leathershop| carried.check_leatherwork(&tan(), shop, &skills, &now());
    assert_eq!(check(&shop).unwrap_err(), LeatherRefused::NoTannery);
    shop.tannery = true;
    assert_eq!(check(&shop).unwrap_err(), LeatherRefused::VatFull);
    shop.vat_room = true;
    assert!(matches!(check(&shop), Ok(LeatherChecked::Tan(_))));
    let rotten = carrying(vec![hide(Some(0)), bark()]);
    let refused = rotten.check_leatherwork(&tan(), &shop, &skills, &now());
    assert_eq!(
        refused.unwrap_err(),
        LeatherRefused::Tan(TanRefused::Rotten)
    );
    let mut stepped = tan();
    stepped.steps = vec![Tool::Awl];
    let refused = carried.check_leatherwork(&stepped, &shop, &skills, &now());
    assert_eq!(refused.unwrap_err(), LeatherRefused::Steps);
}

#[test]
fn a_making_takes_its_tools_from_the_bench_carried_or_town() {
    let skills = Skills::default();
    let bare = carrying(pouch_makings());
    let refused = bare.check_leatherwork(&pouch(), &Leathershop::default(), &skills, &now());
    assert_eq!(
        refused.unwrap_err(),
        LeatherRefused::NoTool(Tool::RoundKnife)
    );
    let town = Leathershop {
        town: true,
        ..Leathershop::default()
    };
    let Ok(LeatherChecked::Make(made)) = bare.check_leatherwork(&pouch(), &town, &skills, &now())
    else {
        panic!("a town has every tool");
    };
    assert!(made.bench, "a town's bench is a bench");
    let mut items = pouch_makings();
    items.push(new_tool(
        Id::for_test(5),
        ItemKind::RoundKnife,
        Quality::Rare,
    ));
    items.push(new_tool(Id::for_test(6), ItemKind::Awl, Quality::Common));
    let carried = carrying(items);
    let checked = carried.check_leatherwork(&pouch(), &Leathershop::default(), &skills, &now());
    let Ok(LeatherChecked::Make(made)) = checked else {
        panic!("carried tools: {checked:?}");
    };
    assert_eq!(made.steps[0].quality, Some(Quality::Rare));
    assert!(!made.bench);
}

#[test]
fn what_is_named_must_be_carried_once() {
    let skills = Skills::default();
    let town = Leathershop {
        town: true,
        ..Leathershop::default()
    };
    let carried = carrying(pouch_makings());
    let mut twice = pouch();
    if let LeatherJob::Make { thread, .. } = &mut twice.job {
        *thread = Some(Id::for_test(3));
    }
    let refused = carried.check_leatherwork(&twice, &town, &skills, &now());
    assert_eq!(refused.unwrap_err(), LeatherRefused::NotCarried);
}

#[test]
fn runs_take_their_steps_time_and_tools_teach_sub_skills() {
    let skills = Skills::default();
    assert_eq!(run_seconds(&pouch(), &skills), 50);
    assert_eq!(run_seconds(&tan(), &skills), TAN_SECONDS);
    let mut learner = Skills::default();
    let carried = carrying(vec![new_tool(
        Id::for_test(5),
        ItemKind::Awl,
        Quality::Common,
    )]);
    assert!(learn_sub_skills(&carried, &mut learner));
    assert!(learner.knows(SkillId::find(STITCHING).unwrap()));
    assert!(!learner.knows(SkillId::find(CLICKING).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut learner), "once");
}
