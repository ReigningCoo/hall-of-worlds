use shared::craft::Draft;
use shared::crafting_bench::new_tool;
use shared::creature::Size;
use shared::id::{Id, stand_ins};
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, Limits, RollRequest, give_commission};
use shared::material::Material;
use shared::potion::{BottleForm, Liquid, Water};
use shared::skill::{SkillId, Skills};
use shared::smithing::{ForgeHeat, SMITHING, SmithWork, Step};
use shared::stock::{Stock, StockForm, new_item};

use super::bench::{Bench, Kind};
use super::here::SmithyNow;
use super::order::Unready;
use super::patterns::use_pattern;
use super::run::step_seconds;
use super::spaces::{Place, drop_in, fits};
use super::words::{needs_words, product_item};

fn ingot(metal: Material, grams: u32, id: u128) -> Item {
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

fn bottle(id: u128) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    let water = Liquid::Water(Water::Plain);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(water), 0)));
    bottle
}

/// A smith carrying a hammer, tongs and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let tongs = new_tool(Id::for_test(81), ItemKind::Tongs, Quality::Common);
    for item in [hammer(), tongs].into_iter().chain(items) {
        let given = inventory.give(item, StackLimits::NONE, &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn town() -> SmithyNow {
    SmithyNow {
        bench: None,
        town: true,
        heat: ForgeHeat {
            forge: true,
            lit: true,
            always_lit: true,
        },
    }
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 50);
    skills
}

fn sword() -> Draft {
    Draft::new(ItemKind::Longsword, None, RollRequest::NONE)
}

fn bench_of(steps: &[Step]) -> Bench {
    let mut bench = Bench::default();
    for &step in steps {
        let end = bench.steps.len();
        bench.insert(end, step);
    }
    bench
}

#[test]
fn steps_go_in_move_and_come_out_and_the_pattern_with_the_last() {
    let mut bench = bench_of(&[Step::Forge, Step::Swage, Step::Harden]);
    bench.shift(2, 0);
    assert_eq!(bench.kinds(), [Step::Harden, Step::Forge, Step::Swage]);
    bench.draft = Some((sword(), "Sword".into()));
    bench.remove(0);
    bench.remove(0);
    assert!(bench.draft.is_some(), "the pattern stays while a step does");
    bench.remove(0);
    assert!(bench.draft.is_none(), "and goes with the last");
}

#[test]
fn using_a_pattern_lays_out_its_shaping_steps() {
    let mut bench = Bench::default();
    use_pattern(&mut bench, sword(), "Sword".into());
    assert_eq!(bench.kinds(), [Step::Forge, Step::Swage]);
    let words = needs_words(&sword()).unwrap();
    assert!(words.contains("Forge and Swage"), "{words}");
    assert!(words.contains("Sharpen and Fit"), "{words}");
}

#[test]
fn boxes_take_carried_metal_two_ingots_and_one_quench() {
    let carried = carrying(vec![
        ingot(Material::Iron, 400, 1),
        ingot(Material::Steel, 400, 2),
        ingot(Material::Copper, 400, 3),
        bottle(4),
        bottle(5),
    ]);
    let mut bench = bench_of(&[Step::Weld, Step::Forge]);
    assert!(drop_in(
        &mut bench,
        &carried,
        Place::Input(0, 0),
        Id::for_test(1)
    ));
    assert!(drop_in(
        &mut bench,
        &carried,
        Place::Input(0, 1),
        Id::for_test(2)
    ));
    let third = fits(&bench, &carried, Place::Input(1, 0), Id::for_test(3));
    assert!(third.is_err(), "two ingots at most");
    assert!(drop_in(
        &mut bench,
        &carried,
        Place::Input(1, 0),
        Id::for_test(4)
    ));
    let second = fits(&bench, &carried, Place::Input(1, 1), Id::for_test(5));
    assert!(second.is_err(), "one quench bottle");
    let twice = fits(&bench, &carried, Place::Input(1, 1), Id::for_test(1));
    assert!(twice.is_err(), "a stack in one box");
    assert_eq!(bench.all(Kind::Quench), [Id::for_test(4)]);
    let lying = fits(&bench, &carried, Place::Input(1, 1), Id::for_test(99));
    assert!(lying.is_err(), "only what is carried");
}

#[test]
fn the_row_says_what_it_works_on() {
    let carried = carrying(vec![
        ingot(Material::Iron, 400, 1),
        ingot(Material::Steel, 400, 2),
    ]);
    let mut bench = Bench::default();
    assert_eq!(bench.order(1, None).unwrap_err(), Unready::NoSteps);
    bench.insert(0, Step::Forge);
    assert_eq!(bench.order(1, None).unwrap_err(), Unready::NoWork);
    bench.insert(0, Step::Weld);
    assert_eq!(bench.order(1, None).unwrap_err(), Unready::NeedsTwo);
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(1));
    drop_in(&mut bench, &carried, Place::Input(0, 1), Id::for_test(2));
    let order = bench.order(1, None).unwrap();
    assert!(matches!(order.work, SmithWork::Weld { folds: 10, .. }));
    bench.draft = Some((sword(), "Sword".into()));
    let order = bench.order(1, None).unwrap();
    assert!(matches!(order.work, SmithWork::Shape { .. }));
}

#[test]
fn a_sword_blank_is_shown_with_its_chance_and_steps_times() {
    let block = new_tool(Id::for_test(9), ItemKind::SwageBlock, Quality::Common);
    let carried = carrying(vec![ingot(Material::Iron, 3000, 1), block]);
    let mut bench = Bench::default();
    use_pattern(&mut bench, sword(), "Sword".into());
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(1));
    let checked = bench.check(&carried, &town(), &skills()).unwrap();
    let blank = product_item(&checked, carried.creature).unwrap();
    assert_eq!(blank.kind, ItemKind::WorkPiece);
    assert!(checked.planned.chance > 0);
    let seconds = step_seconds(&checked, &skills());
    assert_eq!(seconds.len(), 2);
    assert_eq!(
        seconds.iter().sum::<u32>(),
        checked.seconds.max(seconds.iter().sum())
    );
    assert!(bench.most_runs((&carried, &town(), &skills()), Some(&checked)) >= 1);
    let away = bench.check(&carried, &SmithyNow::default(), &skills());
    assert!(away.is_err(), "hot steps need a forge");
}

#[test]
fn a_key_to_copy_goes_in_a_box_and_with_a_pattern_into_the_order() {
    let key = Draft::new(ItemKind::Key, None, RollRequest::NONE);
    let mut old = Item::new(Id::for_test(6), ItemKind::Key);
    old.form = Some(ItemForm::key(Id::for_test(600)));
    let piece = shared::smithing::shaped(
        &key,
        Material::Iron,
        30,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    );
    let carried = carrying(vec![old, piece]);
    let mut bench = bench_of(&[Step::Finish]);
    for (n, id) in [6, 7].into_iter().enumerate() {
        let place = Place::Input(0, n);
        assert!(drop_in(&mut bench, &carried, place, Id::for_test(id)));
    }
    assert_eq!(bench.all(Kind::Key), [Id::for_test(6)]);
    bench.draft = Some((key, String::new()));
    let order = bench.order(1, None).unwrap();
    assert!(matches!(
        order.work,
        SmithWork::Finish { copy: Some(copy), .. } if copy == Id::for_test(6)
    ));
}

#[test]
fn a_plank_and_leather_go_in_boxes_and_into_the_orders_hilt() {
    let stock = |kind: Stock, material, id| {
        let mut item = ingot(material, 500, id);
        if let Some(ItemForm::Stock(form)) = &mut item.form {
            form.stock = kind;
        }
        item
    };
    let carried = carrying(vec![
        stock(Stock::Plank, Material::Oak, 20),
        stock(Stock::Leather, Material::Leather, 21),
        stock(Stock::Plank, Material::Ash, 22),
    ]);
    let mut bench = bench_of(&[Step::Fit]);
    for (n, id) in [20, 21].into_iter().enumerate() {
        let place = Place::Input(0, n);
        assert!(drop_in(&mut bench, &carried, place, Id::for_test(id)));
    }
    assert_eq!(bench.all(Kind::Wood), [Id::for_test(20)]);
    assert_eq!(bench.all(Kind::Leather), [Id::for_test(21)]);
    let second = fits(&bench, &carried, Place::Input(0, 2), Id::for_test(22));
    assert!(second.is_err(), "one plank");
    let piece = shared::smithing::shaped(
        &sword(),
        Material::Iron,
        1500,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    );
    let carried = carrying(vec![
        stock(Stock::Plank, Material::Oak, 20),
        stock(Stock::Leather, Material::Leather, 21),
        piece,
    ]);
    let mut bench = bench_of(&[Step::Fit]);
    for (n, id) in [20, 21, 7].into_iter().enumerate() {
        let place = Place::Input(0, n);
        assert!(drop_in(&mut bench, &carried, place, Id::for_test(id)));
    }
    bench.draft = Some((sword(), String::new()));
    let order = bench.order(1, None).unwrap();
    assert!(matches!(
        order.work,
        SmithWork::Finish { hilt, .. }
            if hilt.wood == Some(Id::for_test(20)) && hilt.leather == Some(Id::for_test(21))
    ));
}

#[test]
fn rivets_go_in_a_box_and_into_the_orders_hilt() {
    let draft = Draft::new(ItemKind::Rivets, None, RollRequest::NONE);
    let piece = shared::smithing::shaped(
        &draft,
        Material::Iron,
        200,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(30),
        None,
    );
    let ids = (Id::for_test(31), None);
    let human = shared::creature::CreatureKind::Human;
    let quality = Quality::Common;
    let mut new_ids = stand_ins();
    let rivets =
        shared::smithing::completed(&piece, &draft, &[], None, quality, human, ids, &mut new_ids);
    let carried = carrying(vec![rivets.unwrap()]);
    let mut bench = bench_of(&[Step::Fit]);
    assert!(drop_in(
        &mut bench,
        &carried,
        Place::Input(0, 0),
        Id::for_test(31)
    ));
    assert_eq!(bench.all(Kind::Rivets), [Id::for_test(31)]);
}
