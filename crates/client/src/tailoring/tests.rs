use shared::craft::Draft;
use shared::dye::Tint;
use shared::fibre::Fibre;
use shared::herb::Rgb;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::{ItemForm, RollRequest};
use shared::material::Material;
use shared::potion::{BottleForm, Liquid};
use shared::skill::{SkillId, Skills};
use shared::stock::{Stock, StockForm, new_item};
use shared::tailoring::{TAILORING, TailorChecked, TailorJob, Tool};

use super::bench::{Bench, Kind};
use super::designs::use_design;
use super::here::ShopNow;
use super::order::Unready;
use super::spaces::{Place, drop_in, fits};
use super::words::{needs_words, product_item};
use shared::tailoring::bottles_for;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut shared::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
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

fn wool_fibre(id: u128) -> Item {
    let mut item = stock(Stock::Fibre, Fibre::SheepWool.thread(), 1000, id);
    if let Some(ItemForm::Stock(form)) = &mut item.form {
        form.source = Some(Fibre::SheepWool.key().to_owned());
    }
    item
}

fn dye_bottle(id: u128) -> Item {
    let tint = Tint {
        colour: Rgb(180, 30, 30),
        fixed: true,
    };
    Item {
        form: Some(ItemForm::Bottle(BottleForm::new(
            Some(Liquid::Dye(tint)),
            1,
        ))),
        ..Item::new(Id::for_test(id), ItemKind::Bottle)
    }
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(TAILORING).unwrap(), 40);
    skills
}

fn town() -> ShopNow {
    ShopNow {
        town: true,
        heat: true,
        ..ShopNow::default()
    }
}

fn bench_of(tools: &[Tool]) -> Bench {
    let mut bench = Bench::default();
    for &tool in tools {
        let end = bench.steps.len();
        bench.insert(end, tool);
    }
    bench
}

fn put(bench: &mut Bench, carried: &Inventory, step: usize, ids: &[u128]) {
    for (n, &id) in ids.iter().enumerate() {
        assert!(drop_in(
            bench,
            carried,
            Place::Input(step, n),
            Id::for_test(id)
        ));
    }
}

#[test]
fn boxes_sort_what_goes_in() {
    let carried = carrying(vec![
        wool_fibre(1),
        stock(Stock::Thread, Material::Linen, 100, 2),
        stock(Stock::Cloth, Material::Wool, 3000, 3),
        dye_bottle(4),
        stock(Stock::Leather, Material::Leather, 2000, 5),
    ]);
    let mut bench = bench_of(&[Tool::Shears, Tool::Vat]);
    put(&mut bench, &carried, 0, &[1, 2, 3]);
    put(&mut bench, &carried, 1, &[4]);
    assert_eq!(bench.all(&[Kind::Fibre]), [Id::for_test(1)]);
    assert_eq!(bench.all(&[Kind::Thread]), [Id::for_test(2)]);
    assert_eq!(bench.all(&[Kind::Cloth]), [Id::for_test(3)]);
    assert_eq!(bench.all(&[Kind::Dye]), [Id::for_test(4)]);
    let leather = fits(&bench, &carried, Place::Input(1, 1), Id::for_test(5));
    assert!(leather.is_err(), "leather is Leatherwork's");
}

#[test]
fn fibre_is_spun_into_thread_with_no_design() {
    let carried = carrying(vec![wool_fibre(1)]);
    let mut bench = bench_of(&[Tool::Cards, Tool::Spindle]);
    assert_eq!(
        bench.check(&carried, &town(), &skills()).unwrap_err(),
        Unready::NoInput
    );
    put(&mut bench, &carried, 0, &[1]);
    let checked = bench.check(&carried, &town(), &skills()).unwrap();
    assert!(matches!(checked, TailorChecked::Process(_)));
    let made = product_item(&checked, carried.creature).unwrap();
    assert_eq!(made.stock().unwrap().stock, Stock::Thread);
    assert_eq!(
        bench.most_runs((&carried, &town(), &skills()), Some(&checked)),
        1
    );
    let (order, _) = bench
        .checked_order(1, (&carried, &town(), &skills()))
        .unwrap();
    assert!(matches!(
        order.job,
        TailorJob::Process { combed: false, .. }
    ));
}

#[test]
fn a_design_lays_out_shears_and_needle_and_is_made() {
    let carried = carrying(vec![
        stock(Stock::Cloth, Material::Wool, 5000, 3),
        stock(Stock::Thread, Material::Linen, 200, 4),
    ]);
    let mut bench = Bench::default();
    let draft = Draft::new(ItemKind::Tunic, None, RollRequest::NONE);
    assert!(needs_words(&draft).contains("Shears"));
    use_design(&mut bench, draft, "Tunic".to_owned());
    assert_eq!(bench.tools(), [Tool::Shears, Tool::Needle]);
    put(&mut bench, &carried, 0, &[3, 4]);
    let checked = bench.check(&carried, &town(), &skills()).unwrap();
    let made = product_item(&checked, carried.creature).unwrap();
    assert_eq!(made.kind, ItemKind::Tunic);
}

#[test]
fn only_the_dye_needed_is_named() {
    let (a, b) = (Id::for_test(1), Id::for_test(2));
    assert_eq!(bottles_for(&[(a, 5), (b, 5)], 650), [(a, 5), (b, 2)]);
    assert_eq!(bottles_for(&[(a, 5), (b, 5)], 100), [(a, 1)]);
    assert!(bottles_for(&[(a, 5)], 0).is_empty());
    let mut items = vec![
        stock(Stock::Cloth, Material::Wool, 5000, 3),
        stock(Stock::Thread, Material::Linen, 200, 4),
    ];
    items.extend((10..20).map(dye_bottle));
    let carried = carrying(items);
    let mut bench = Bench::default();
    let draft = Draft::new(ItemKind::Tunic, None, RollRequest::NONE);
    use_design(&mut bench, draft, "Red tunic".to_owned());
    bench.insert(2, Tool::Vat);
    put(&mut bench, &carried, 0, &[3, 4]);
    put(&mut bench, &carried, 2, &[10]);
    let (order, checked) = bench
        .checked_order(1, (&carried, &town(), &skills()))
        .unwrap();
    let TailorJob::Make { dyes, .. } = &order.job else {
        panic!("a making");
    };
    let TailorChecked::Make(made) = checked else {
        panic!("a making");
    };
    let wanted = made.uses.dye_ml.div_ceil(100);
    assert!(wanted > 0 && wanted < 10, "{wanted} bottles");
    assert_eq!(dyes[0].1, wanted);
}

#[test]
fn more_runs_name_every_bottle_of_the_same_dye() {
    let mut items = vec![
        stock(Stock::Cloth, Material::Wool, 50_000, 3),
        stock(Stock::Thread, Material::Linen, 2000, 4),
    ];
    items.extend((10..70).map(dye_bottle));
    let carried = carrying(items);
    let mut bench = Bench::default();
    let draft = Draft::new(ItemKind::Tunic, None, RollRequest::NONE);
    use_design(&mut bench, draft, "Red tunic".to_owned());
    bench.insert(2, Tool::Vat);
    put(&mut bench, &carried, 0, &[3, 4]);
    let stacks: Vec<Id> = (carried.items.iter())
        .map(|placed| &placed.item)
        .filter(|item| item.kind == ItemKind::Bottle)
        .map(|item| item.id)
        .take(2)
        .collect();
    let held: u32 = (stacks.iter())
        .map(|&id| carried.find(id).unwrap().count())
        .sum();
    for (place, &id) in stacks.iter().enumerate() {
        assert!(drop_in(&mut bench, &carried, Place::Input(2, place), id));
    }
    let named = |count| {
        let (order, checked) = bench
            .checked_order(count, (&carried, &town(), &skills()))
            .unwrap();
        let TailorJob::Make { dyes, .. } = order.job else {
            panic!("a making");
        };
        let bottles: u32 = dyes.iter().map(|&(_, count)| count).sum();
        (bottles, checked)
    };
    let (one, checked) = named(1);
    assert!(one < held, "{one} of {held}");
    assert_eq!(named(3).0, held);
    let most = bench.most_runs((&carried, &town(), &skills()), Some(&checked));
    // Each run's bath by its own roll: all from the bottles named.
    assert!((2..=held).contains(&most), "{most} of {held}");
    // A hireling uses its own, so no count of the player's is sent.
    let order = bench.hireling_order(3, (&carried, &town())).unwrap();
    let TailorJob::Make { dyes, .. } = order.job else {
        panic!("a making");
    };
    // The two stacks are one Dye, named once.
    assert_eq!(dyes.len(), 1);
    assert_eq!(dyes[0].0, stacks[0]);
    assert!(dyes[0].1 > 1000 * held, "{dyes:?}");
}

#[test]
fn a_hireling_is_told_a_blends_proportions() {
    let blue = |id| {
        let mut dye = dye_bottle(id);
        let tint = Tint {
            colour: Rgb(20, 20, 160),
            fixed: true,
        };
        dye.form = Some(ItemForm::Bottle(BottleForm::new(
            Some(Liquid::Dye(tint)),
            1,
        )));
        dye
    };
    let mut items = vec![
        stock(Stock::Cloth, Material::Wool, 5000, 3),
        stock(Stock::Thread, Material::Linen, 200, 4),
    ];
    items.extend((10..13).map(dye_bottle));
    items.push(blue(20));
    let carried = carrying(items);
    let mut bench = Bench::default();
    let draft = Draft::new(ItemKind::Tunic, None, RollRequest::NONE);
    use_design(&mut bench, draft, "Tunic".to_owned());
    bench.insert(2, Tool::Vat);
    put(&mut bench, &carried, 0, &[3, 4]);
    let stacks: Vec<(Id, u32)> = (carried.items.iter())
        .map(|placed| &placed.item)
        .filter(|item| item.kind == ItemKind::Bottle)
        .map(|item| (item.id, item.count()))
        .collect();
    assert_eq!(stacks.len(), 2);
    for (place, &(id, _)) in stacks.iter().enumerate() {
        assert!(drop_in(&mut bench, &carried, Place::Input(2, place), id));
    }
    let order = bench.hireling_order(1, (&carried, &town())).unwrap();
    let TailorJob::Make { dyes, .. } = order.job else {
        panic!("a making");
    };
    let ids: Vec<Id> = dyes.iter().map(|&(id, _)| id).collect();
    assert_eq!(ids, [stacks[0].0, stacks[1].0]);
    // Three red to one blue, whichever stack came first.
    assert_eq!(dyes[0].1 * stacks[1].1, dyes[1].1 * stacks[0].1);
}
