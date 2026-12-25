use shared::craft::Draft;
use shared::glass::{Colourant, GlassColour, new_colourant};
use shared::glassblowing::{GLASSBLOWING, GlassChecked, GlassJob, Tool, glass_piece};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::RollRequest;
use shared::material::Material;
use shared::skill::{SkillId, Skills};
use shared::stock::{Stock, StockForm, new_item};
use shared::ware::Finish;

use super::bench::{Bench, Kind};
use super::forms::use_form;
use super::here::WorksNow;
use super::order::Unready;
use super::run::step_seconds;
use super::spaces::{Place, drop_in, fits};
use super::words::{needs_words, product_item};

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut shared::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn many(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
    item
}

fn ingot(material: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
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

fn glass(grams: u32, id: u128) -> Item {
    glass_piece(
        GlassColour::Green,
        grams,
        Quality::Common,
        Id::for_test(id),
        None,
    )
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(GLASSBLOWING).unwrap(), 40);
    skills
}

fn town() -> WorksNow {
    WorksNow {
        town: true,
        ..WorksNow::default()
    }
}

fn check(bench: &Bench, carried: &Inventory, works: &WorksNow) -> Result<GlassChecked, Unready> {
    bench.check(carried, works, &skills())
}

fn bench_of(steps: &[Tool]) -> Bench {
    let mut bench = Bench::default();
    for &step in steps {
        let end = bench.steps.len();
        bench.insert(end, step);
    }
    bench
}

fn put_all(bench: &mut Bench, carried: &Inventory, step: usize, ids: &[u128]) {
    for (n, &id) in ids.iter().enumerate() {
        let put = drop_in(bench, carried, Place::Input(step, n), Id::for_test(id));
        assert!(put, "box {n} takes {id}");
    }
}

#[test]
fn boxes_sort_what_goes_in() {
    let carried = carrying(vec![
        many(ItemKind::Sand, 2, 1),
        many(ItemKind::Lime, 2, 2),
        ingot(Material::Lead, 1000, 3),
        new_colourant(Colourant::Cobalt, 2, Id::for_test(4), None),
        glass(500, 5),
        many(ItemKind::Soda, 2, 6),
        ingot(Material::Gold, 10, 7),
    ]);
    let mut bench = bench_of(&[Tool::GlassPot]);
    put_all(&mut bench, &carried, 0, &[1, 2, 3, 4, 5]);
    assert_eq!(bench.all(Kind::Sand), [Id::for_test(1)]);
    assert_eq!(bench.all(Kind::Lime), [Id::for_test(2)]);
    assert_eq!(bench.all(Kind::Flux), [Id::for_test(3)]);
    assert_eq!(bench.all(Kind::Colourant), [Id::for_test(4)]);
    assert_eq!(bench.all(Kind::Glass), [Id::for_test(5)]);
    let second = fits(&bench, &carried, Place::Input(0, 5), Id::for_test(6));
    assert!(second.is_err(), "one flux");
    let gold = fits(&bench, &carried, Place::Input(0, 5), Id::for_test(7));
    assert!(gold.is_err(), "one colourant, a Gold ingot counting as one");
}

#[test]
fn the_glass_pot_alone_melts_in_town() {
    let carried = carrying(vec![
        many(ItemKind::Sand, 2, 1),
        many(ItemKind::Soda, 2, 2),
        many(ItemKind::Lime, 2, 3),
    ]);
    let mut bench = bench_of(&[Tool::GlassPot]);
    put_all(&mut bench, &carried, 0, &[1, 2, 3]);
    let order = bench.order(1, &carried, &town()).unwrap();
    assert!(matches!(
        order.job,
        GlassJob::Melt {
            sand: 2,
            lime: 2,
            ..
        }
    ));
    let checked = check(&bench, &carried, &town()).unwrap();
    let made = product_item(&checked, carried.creature).unwrap();
    let stock = made.stock().unwrap();
    assert_eq!(stock.stock, Stock::Glass);
    assert_eq!(stock.glass_colour(), Some(GlassColour::Clear));
    assert_eq!(step_seconds(&checked, &skills()).len(), 1);
    assert_eq!(
        bench.most_runs((&carried, &town(), &skills()), Some(&checked)),
        1
    );
    let away = check(&bench, &carried, &WorksNow::default());
    assert!(away.is_err(), "melting needs a furnace");
    bench.insert(1, Tool::BlowingIron);
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::PotAlone
    );
}

#[test]
fn a_form_lays_out_its_tools_and_blows_a_bottle_in_its_colour() {
    let carried = carrying(vec![glass(3000, 5)]);
    let mut bench = Bench::default();
    let bottle = Draft::new(ItemKind::Bottle, None, RollRequest::NONE);
    use_form(&mut bench, bottle, "Bottle".into());
    assert_eq!(bench.tools(), [Tool::BlowingIron, Tool::Jacks, Tool::Lehr]);
    assert!(needs_words(&bottle).contains("Blowing Iron"));
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::OneGlass
    );
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(5));
    let checked = check(&bench, &carried, &town()).unwrap();
    let made = product_item(&checked, carried.creature).unwrap();
    assert_eq!(made.kind, ItemKind::Bottle);
    assert_eq!(made.finish(), Some(Finish::Glass(GlassColour::Green)));
    assert_eq!(step_seconds(&checked, &skills()).len(), 3);
    assert!(bench.most_runs((&carried, &town(), &skills()), Some(&checked)) >= 1);
    let away = check(&bench, &carried, &WorksNow::default());
    assert!(away.is_err(), "no furnace, and no town's");
    // Into a mould the Jacks aren't needed.
    bench.remove(1);
    assert!(check(&bench, &carried, &town()).is_err());
    bench.mould = true;
    assert!(check(&bench, &carried, &town()).is_ok());
}

#[test]
fn a_goblet_is_finished_on_the_pontil() {
    let mut bench = Bench::default();
    let mut request = RollRequest::NONE;
    request.vessel = Some(shared::vessel::VesselKind::Goblet);
    use_form(
        &mut bench,
        Draft::new(ItemKind::Vessel, None, request),
        "Goblet".into(),
    );
    assert_eq!(
        bench.tools(),
        [Tool::BlowingIron, Tool::Jacks, Tool::Pontil, Tool::Lehr]
    );
}

#[test]
fn blowing_asks_for_a_form_and_only_glass() {
    let carried = carrying(vec![many(ItemKind::Sand, 1, 1), glass(3000, 5)]);
    let mut bench = bench_of(&[Tool::BlowingIron]);
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::NoForm
    );
    let bottle = Draft::new(ItemKind::Bottle, None, RollRequest::NONE);
    use_form(&mut bench, bottle, "Bottle".into());
    put_all(&mut bench, &carried, 0, &[1, 5]);
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::MeltOnly
    );
}
