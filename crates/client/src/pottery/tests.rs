use shared::clay::{Glaze, new_glaze};
use shared::craft::Draft;
use shared::glass::{Colourant, new_colourant};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use shared::item_form::RollRequest;
use shared::lang::{Lang, Language};
use shared::material::Material;
use shared::pottery::{
    DRYING_SECONDS, FireRefused, FormRefused, Glazing, PotChecked, PotJob, PotOrderRefused, Tool,
};
use shared::skill::Skills;
use shared::stock::{Stock, StockForm, new_item};
use shared::vessel::VesselKind;
use shared::ware::Finish;

use super::bench::{Bench, Kind};
use super::forms::use_form;
use super::here::ShopNow;
use super::order::{Unready, settle};
use super::refusals::unready_words;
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

fn clay(body: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Clay,
        material: body,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn town() -> ShopNow {
    ShopNow {
        wheel: true,
        kiln: true,
        lit: true,
        town: true,
        ..ShopNow::default()
    }
}

fn vessel(vessel: VesselKind) -> Draft {
    let request = RollRequest {
        vessel: Some(vessel),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Vessel, None, request)
}

fn check(bench: &Bench, carried: &Inventory, shop: &ShopNow) -> Result<PotChecked, Unready> {
    bench.check(carried, shop, &Skills::default())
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
fn boxes_sort_what_goes_in() {
    let carried = carrying(vec![
        clay(Material::Stoneware, 5000, 1),
        many(ItemKind::Sand, 3, 2),
        many(ItemKind::Grog, 3, 3),
        new_glaze(Glaze::Lead, 2, Id::for_test(4), None),
        new_colourant(Colourant::CopperOxide, 1, Id::for_test(5), None),
        clay(Material::Earthenware, 5000, 6),
    ]);
    let mut bench = bench_of(&[Tool::WedgingWire, Tool::Kiln]);
    for (n, id) in [1, 2].into_iter().enumerate() {
        assert!(drop_in(
            &mut bench,
            &carried,
            Place::Input(0, n),
            Id::for_test(id)
        ));
    }
    for (n, id) in [4, 5].into_iter().enumerate() {
        assert!(drop_in(
            &mut bench,
            &carried,
            Place::Input(1, n),
            Id::for_test(id)
        ));
    }
    assert_eq!(bench.all(Kind::Clay), [Id::for_test(1)]);
    assert_eq!(bench.all(Kind::Sand), [Id::for_test(2)]);
    assert_eq!(bench.all(Kind::Glaze), [Id::for_test(4)]);
    assert_eq!(bench.all(Kind::Colourant), [Id::for_test(5)]);
    let grog = fits(&bench, &carried, Place::Input(0, 2), Id::for_test(3));
    assert!(grog.is_err(), "one temper");
    let second = fits(&bench, &carried, Place::Input(1, 2), Id::for_test(6));
    assert!(second.is_err(), "one lump of clay");
    bench.draft = Some((vessel(VesselKind::Cup), "Cup".into()));
    let mixed = check(&bench, &carried, &town());
    assert_eq!(mixed.unwrap_err(), Unready::OtherInputs);
}

#[test]
fn a_form_lays_out_its_steps_and_throws_greenware() {
    let mut jug = Bench::default();
    use_form(&mut jug, vessel(VesselKind::Jug), "Jug".into());
    let turned = [Tool::WedgingWire, Tool::Wheel, Tool::TurningTool];
    assert_eq!(jug.tools(), turned, "a jug is turned");
    let carried = carrying(vec![
        clay(Material::Stoneware, 20_000, 1),
        many(ItemKind::Sand, 9, 2),
    ]);
    let mut bench = Bench::default();
    use_form(&mut bench, vessel(VesselKind::Cup), "Cup".into());
    assert_eq!(bench.tools(), [Tool::WedgingWire, Tool::Wheel]);
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(1));
    drop_in(&mut bench, &carried, Place::Input(0, 1), Id::for_test(2));
    let checked = check(&bench, &carried, &town()).unwrap();
    let greenware = product_item(&checked, carried.creature).unwrap();
    assert!(greenware.work().is_some_and(|work| work.is_greenware()));
    let mut order = bench.order(2, &town(), &carried).unwrap();
    assert!(matches!(order.job, PotJob::Form { sand: 9, .. }));
    settle(&mut order, &checked);
    let PotJob::Form { sand, .. } = order.job else {
        panic!("a forming");
    };
    assert!((1..9).contains(&sand), "a run's temper: {sand}");
    assert!(bench.most_runs((&carried, &town(), &Skills::default()), Some(&checked)) > 1);
    assert_eq!(step_seconds(&order, &Skills::default()).len(), 2);
    let away = check(&bench, &carried, &ShopNow::default());
    let refused = Unready::Refused(PotOrderRefused::NoTool(Tool::WedgingWire));
    assert_eq!(
        away.unwrap_err(),
        refused,
        "no tools carried, and no town's"
    );
}

#[test]
fn greenware_fires_with_a_green_lead_glaze() {
    let mut thrown = carrying(vec![clay(Material::Stoneware, 20_000, 1)]);
    let mut bench = Bench::default();
    use_form(&mut bench, vessel(VesselKind::Jug), "Jug".into());
    drop_in(&mut bench, &thrown, Place::Input(0, 0), Id::for_test(1));
    let formed = check(&bench, &thrown, &town()).unwrap();
    let greenware = product_item(&formed, thrown.creature).unwrap();
    thrown = carrying(vec![
        greenware.clone(),
        new_glaze(Glaze::Lead, 9, Id::for_test(4), None),
        new_colourant(Colourant::CopperOxide, 2, Id::for_test(5), None),
    ]);
    let mut kiln = bench_of(&[Tool::Kiln, Tool::GlazeMop, Tool::Kiln]);
    kiln.draft = bench.draft.clone();
    for (n, id) in [greenware.id, Id::for_test(4), Id::for_test(5)]
        .into_iter()
        .enumerate()
    {
        assert!(drop_in(&mut kiln, &thrown, Place::Input(0, n), id));
    }
    let fired = check(&kiln, &thrown, &town()).unwrap();
    let jug = product_item(&fired, thrown.creature).unwrap();
    assert_eq!(jug.kind, ItemKind::Vessel);
    let green = Glazing::Lead { green: true };
    assert_eq!(jug.finish(), Some(Finish::Glaze(green)));
    assert_eq!(
        kiln.most_runs((&thrown, &town(), &Skills::default()), Some(&fired)),
        1
    );
    let order = kiln.order(1, &town(), &thrown).unwrap();
    let seconds = step_seconds(&order, &Skills::default());
    assert_eq!(seconds[0], Tool::Kiln.first_seconds() + DRYING_SECONDS);
    let cold = ShopNow {
        lit: false,
        town: false,
        ..town()
    };
    let mut bisque = bench_of(&[Tool::Kiln]);
    bisque.draft = bench.draft.clone();
    drop_in(&mut bisque, &thrown, Place::Input(0, 0), greenware.id);
    assert!(check(&bisque, &thrown, &town()).is_ok());
    let refused = Unready::Refused(PotOrderRefused::Fire(FireRefused::NoKiln));
    assert_eq!(check(&bisque, &thrown, &cold).unwrap_err(), refused);
}

#[test]
fn every_reason_has_words() {
    let lang = Lang::new(Language::English);
    let mut reasons = vec![
        Unready::NoSteps,
        Unready::NoForm,
        Unready::NoClay,
        Unready::NoGreenware,
        Unready::OtherInputs,
        Unready::Refused(PotOrderRefused::NoTool(Tool::Wheel)),
        Unready::Refused(PotOrderRefused::NotCarried),
    ];
    let forms = [
        FormRefused::NotMade,
        FormRefused::DraftUnfit,
        FormRefused::NotCeramic,
        FormRefused::NoWheel,
        FormRefused::Order,
        FormRefused::MissingTool(Tool::TurningTool),
        FormRefused::WrongClay,
        FormRefused::TwoTempers,
        FormRefused::WrongTemper,
        FormRefused::NeedsGrog,
        FormRefused::TooLittleTemper,
        FormRefused::TooLittle,
    ];
    let fires = [
        FireRefused::NotMade,
        FireRefused::DraftUnfit,
        FireRefused::NotGreenware,
        FireRefused::OtherKind,
        FireRefused::NoKiln,
        FireRefused::Order,
        FireRefused::MissingTool(Tool::GlazeMop),
        FireRefused::NoGlaze,
        FireRefused::WrongGlaze,
        FireRefused::Unsuited,
        FireRefused::Refractory,
        FireRefused::TooLittleGlaze,
    ];
    reasons.extend(forms.map(|why| Unready::Refused(PotOrderRefused::Form(why))));
    reasons.extend(fires.map(|why| Unready::Refused(PotOrderRefused::Fire(why))));
    for why in reasons {
        let words = unready_words(why, &lang);
        assert!(
            !words.is_empty() && !words.contains('{'),
            "{why:?}: {words}"
        );
    }
    for draft in [
        vessel(VesselKind::Jug),
        Draft::new(ItemKind::Cupel, None, RollRequest::NONE),
        Draft::new(ItemKind::Longsword, None, RollRequest::NONE),
    ] {
        let words = needs_words(&draft, &lang);
        assert!(!words.contains('{'), "{words}");
    }
}
