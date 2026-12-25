use shared::cask::Toast;
use shared::craft::Draft;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, RollRequest};
use shared::material::Material;
use shared::potion::{BottleForm, Liquid, Oil, Water};
use shared::woodcutting::new_log;
use shared::woodwork::{Blank, Tool, WoodCut, Work, new_wood_piece};

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use super::order::Unready;
use super::plans::use_plan;
use super::spaces::{Place, drop_in, fits, swap_boxes};

fn carrying(items: Vec<Item>) -> Inventory {
    // Room for whole planks.
    let mut inventory = Inventory {
        size: (10, 6),
        ..Inventory::default()
    };
    let stand_ins = &mut shared::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn stave(n: u128) -> Item {
    let cut = WoodCut {
        blank: Blank::Stave,
        green_day: None,
    };
    new_wood_piece(
        Material::Oak,
        cut,
        2000,
        Quality::Common,
        Id::for_test(n),
        None,
    )
}

fn bottle(n: u128, liquid: Liquid) -> Item {
    let mut bottle = Item::new(Id::for_test(n), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 0)));
    bottle
}

fn bench_of(tools: &[Tool]) -> Bench {
    let mut bench = Bench::default();
    for &tool in tools {
        let end = bench.steps.len();
        bench.insert(end, tool);
    }
    bench
}

#[test]
fn steps_go_in_move_and_come_out() {
    let mut bench = bench_of(&[Tool::Axe, Tool::Drawknife, Tool::Chisel]);
    bench.shift(0, 3);
    let tools: Vec<Tool> = bench.steps.iter().map(|s| s.tool).collect();
    assert_eq!(tools, [Tool::Drawknife, Tool::Chisel, Tool::Axe]);
    bench.draft = Some((
        Draft::new(ItemKind::Bow, None, RollRequest::NONE),
        "Bow".into(),
    ));
    bench.remove(0);
    bench.remove(0);
    assert!(bench.draft.is_some(), "the plan stays while a step does");
    bench.remove(0);
    assert!(bench.draft.is_none(), "and goes with the last");
}

#[test]
fn boxes_take_wood_carried_or_lying_and_one_finish() {
    let carried = carrying(vec![
        stave(1),
        bottle(2, Liquid::Oil(Oil::Neutral)),
        bottle(3, Liquid::Oil(Oil::Nut)),
        bottle(4, Liquid::Water(Water::Salt)),
    ]);
    let log = new_log(Material::Oak, Id::for_test(5), None);
    let shop = ShopNow {
        lying: vec![log],
        ..ShopNow::default()
    };
    let to_hand = (&carried, &shop);
    let mut bench = bench_of(&[Tool::Axe, Tool::Drawknife]);
    assert!(drop_in(
        &mut bench,
        to_hand,
        Place::Input(0, 0),
        Id::for_test(5)
    ));
    assert!(drop_in(
        &mut bench,
        to_hand,
        Place::Input(0, 1),
        Id::for_test(1)
    ));
    assert!(drop_in(
        &mut bench,
        to_hand,
        Place::Input(1, 0),
        Id::for_test(2)
    ));
    assert_eq!(bench.all(Kind::Wood), [Id::for_test(5), Id::for_test(1)]);
    assert_eq!(bench.all(Kind::Finish), [Id::for_test(2)]);
    let second = fits(&bench, to_hand, Place::Input(0, 2), Id::for_test(3));
    assert_eq!(second, Err("Only one finish"));
    let brine = fits(&bench, to_hand, Place::Input(1, 1), Id::for_test(4));
    assert_eq!(brine, Err("Only oil or a potion finishes wood"));
    let twice = fits(&bench, to_hand, Place::Input(1, 1), Id::for_test(1));
    assert_eq!(twice, Err("Already in another box"));
    assert!(fits(&bench, to_hand, Place::Draft, Id::for_test(1)).is_err());
    assert!(swap_boxes(&mut bench, ((1, 0), (0, 0))));
    assert_eq!(
        bench.steps[0].inputs.get(0).map(|i| i.kind),
        Some(Kind::Finish)
    );
}

#[test]
fn with_no_plan_it_processes_and_with_one_it_makes() {
    let carried = carrying(vec![stave(1), bottle(2, Liquid::Oil(Oil::Neutral))]);
    let shop = ShopNow::default();
    let mut bench = bench_of(&[]);
    assert_eq!(bench.order(1, None), Err(Unready::NoSteps));
    bench.insert(0, Tool::Drawknife);
    assert_eq!(bench.order(1, None), Err(Unready::NoWood));
    drop_in(
        &mut bench,
        (&carried, &shop),
        Place::Input(0, 0),
        Id::for_test(1),
    );
    let order = bench.order(2, Some((3, 4))).unwrap();
    assert!(matches!(order.work, Work::Process { input, .. } if input == Id::for_test(1)));
    assert_eq!((order.count, order.bench), (2, Some((3, 4))));
    drop_in(
        &mut bench,
        (&carried, &shop),
        Place::Input(0, 1),
        Id::for_test(2),
    );
    use_plan(
        &mut bench,
        Draft::new(ItemKind::Bow, None, RollRequest::NONE),
        "Bow".into(),
    );
    let Work::Make { parts, finish, .. } = bench.order(1, None).unwrap().work else {
        panic!("a plan makes");
    };
    assert_eq!(
        (parts, finish),
        (vec![Id::for_test(1)], Some(Id::for_test(2)))
    );
}

#[test]
fn using_a_plan_on_an_empty_row_lays_out_its_tools() {
    let mut bench = Bench::default();
    use_plan(
        &mut bench,
        Draft::new(ItemKind::Crossbow, None, RollRequest::NONE),
        "Crossbow".into(),
    );
    let tools: Vec<Tool> = bench.steps.iter().map(|s| s.tool).collect();
    assert_eq!(tools, [Tool::Drawknife, Tool::Chisel, Tool::Mallet]);
    use_plan(
        &mut bench,
        Draft::new(ItemKind::Bow, None, RollRequest::NONE),
        "Bow".into(),
    );
    assert_eq!(bench.steps.len(), 3, "a row already built is kept");
}

#[test]
fn a_shop_planks_order_checks_against_the_rules() {
    let carried = carrying(vec![stave(1)]);
    let shop = ShopNow::default();
    let mut bench = bench_of(&[Tool::Axe, Tool::Drawknife]);
    drop_in(
        &mut bench,
        (&carried, &shop),
        Place::Input(0, 0),
        Id::for_test(1),
    );
    use_plan(
        &mut bench,
        Draft::new(ItemKind::Bow, None, RollRequest::NONE),
        "Bow".into(),
    );
    let skills = shared::skill::Skills::default();
    // No axe nor drawknife carried, and no town.
    assert!(matches!(
        bench.check(&carried, &shop, &skills),
        Err(Unready::Refused(shared::woodwork::WoodRefused::NoTool(
            Tool::Axe
        )))
    ));
}

#[test]
fn a_casks_toast_stays_with_the_cask() {
    let toasted = |kind| {
        let mut bench = bench_of(&[Tool::Lathe]);
        bench.toast = Toast::Heavy;
        let draft = Draft::new(kind, None, RollRequest::NONE);
        bench.draft = Some((draft, "Plan".to_owned()));
        match bench.order(1, None).unwrap().work {
            Work::Make { toast, .. } => toast,
            Work::Process { .. } => panic!("a plan is made"),
        }
    };
    assert_eq!(toasted(ItemKind::Cask), Toast::Heavy);
    assert_eq!(toasted(ItemKind::Bowl), Toast::Untoasted);
}

#[test]
fn what_a_plan_makes_is_shown_in_its_wood() {
    let stave = |n, grams| {
        let cut = WoodCut {
            blank: Blank::Stave,
            green_day: None,
        };
        let id = Id::for_test(n);
        new_wood_piece(Material::Oak, cut, grams, Quality::Common, id, None)
    };
    let carried = carrying(vec![stave(1, 20_000), stave(2, 19_000)]);
    let shop = ShopNow {
        town: true,
        fire: true,
        ..ShopNow::default()
    };
    let mut bench = bench_of(&[Tool::Drawknife, Tool::Mallet]);
    bench.toast = Toast::Heavy;
    let draft = Draft::new(ItemKind::Cask, None, RollRequest::NONE);
    bench.draft = Some((draft, "Cask".to_owned()));
    for (place, n) in [(0, 1), (1, 2)] {
        let box_at = Place::Input(0, place);
        drop_in(&mut bench, (&carried, &shop), box_at, Id::for_test(n));
    }
    let skills = shared::skill::Skills::default();
    let checked = bench.check(&carried, &shop, &skills).unwrap();
    let (cask, _) = super::words::product_item(&checked, &carried, shop.today).unwrap();
    let Some(ItemForm::Cask(form)) = &cask.form else {
        panic!("a cask");
    };
    assert_eq!((form.wood, form.toast), (Material::Oak, Toast::Heavy));
}
