use shared::butchery::{ButcheredForm, Piece};
use shared::craft::Draft;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, MadeAt, Quality, StackLimits};
use shared::item_form::{ItemForm, RollRequest};
use shared::leatherwork::{LEATHERWORK, LeatherChecked, LeatherJob, Tool};
use shared::material::Material;
use shared::skill::{SkillId, Skills};
use shared::stock::{Stock, StockForm, new_item};
use shared::tanning::Soaking;
use shared::world::WorldId;

use super::bench::{Bench, Kind, Step};
use super::here::ShopNow;
use super::order::{Checking, Unready};
use super::run::step_seconds;
use super::spaces::{Place, drop_in, fits};
use super::templates::use_template;
use super::vat::hide_line;
use super::words::{needs_words, product_item};

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut shared::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn hide(id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::AnimalPart);
    item.quality = Some(Quality::Common);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece: Piece::Hide,
        name: "hide".to_owned(),
        grams: 1000,
        coat: None,
    }));
    item
}

fn many(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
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

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(LEATHERWORK).unwrap(), 40);
    skills
}

fn town() -> ShopNow {
    ShopNow {
        town: true,
        ..ShopNow::default()
    }
}

fn pouch() -> Draft {
    Draft::new(ItemKind::Pouch, None, RollRequest::NONE)
}

fn check(bench: &Bench, carried: &Inventory, shop: &ShopNow) -> Result<LeatherChecked, Unready> {
    let skills = skills();
    let checking = Checking {
        shop,
        skills: &skills,
        now: Some(MadeAt {
            world: WorldId(uuid::Uuid::nil()),
            minute: 0,
        }),
        vat_room: true,
    };
    bench.check(carried, &checking)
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
fn boxes_sort_what_goes_in() {
    let carried = carrying(vec![
        hide(1),
        many(ItemKind::Tanbark, 4, 2),
        stock(Stock::Leather, Material::Leather, 2000, 3),
        stock(Stock::Thread, Material::Linen, 100, 4),
        many(ItemKind::Rivets, 20, 5),
        hide(6),
    ]);
    let mut bench = bench_of(&[Step::Vat, Step::Tool(Tool::Awl)]);
    for (n, id) in [1, 2].into_iter().enumerate() {
        assert!(drop_in(
            &mut bench,
            &carried,
            Place::Input(0, n),
            Id::for_test(id)
        ));
    }
    for (n, id) in [3, 4, 5].into_iter().enumerate() {
        assert!(drop_in(
            &mut bench,
            &carried,
            Place::Input(1, n),
            Id::for_test(id)
        ));
    }
    assert_eq!(bench.all(Kind::Hide), [Id::for_test(1)]);
    assert_eq!(bench.all(Kind::Agent), [Id::for_test(2)]);
    assert_eq!(bench.all(Kind::Leather), [Id::for_test(3)]);
    assert_eq!(bench.all(Kind::Thread), [Id::for_test(4)]);
    assert_eq!(bench.all(Kind::Metal), [Id::for_test(5)]);
    let second = fits(&bench, &carried, Place::Input(0, 2), Id::for_test(6));
    assert!(second.is_err(), "one hide at a time");
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::VatAlone
    );
}

#[test]
fn the_vat_alone_tans_a_hide_in_town() {
    let carried = carrying(vec![hide(1), many(ItemKind::Tanbark, 4, 2)]);
    let mut bench = bench_of(&[Step::Vat]);
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::NoHide
    );
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(1));
    drop_in(&mut bench, &carried, Place::Input(0, 1), Id::for_test(2));
    let order = bench.order(1, &town()).unwrap();
    assert!(order.steps.is_empty());
    assert!(matches!(order.job, LeatherJob::Tan { .. }));
    let checked = check(&bench, &carried, &town()).unwrap();
    let leather = product_item(&checked, carried.creature).unwrap();
    assert_eq!(leather.stock().map(|s| s.material), Some(Material::Leather));
    let away = check(&bench, &carried, &ShopNow::default());
    assert!(away.is_err(), "tanning needs a Tannery");
    assert_eq!(step_seconds(&order, &skills()).len(), 1);
}

#[test]
fn a_template_lays_out_its_tools_and_makes_a_pouch() {
    let carried = carrying(vec![
        stock(Stock::Leather, Material::Leather, 2000, 3),
        stock(Stock::Thread, Material::Linen, 100, 4),
    ]);
    let mut bench = Bench::default();
    use_template(&mut bench, pouch(), "Pouch".into());
    assert_eq!(bench.tools(), [Tool::RoundKnife, Tool::Awl]);
    assert!(needs_words(&pouch()).contains("Round Knife and Awl"));
    drop_in(&mut bench, &carried, Place::Input(0, 0), Id::for_test(3));
    drop_in(&mut bench, &carried, Place::Input(1, 0), Id::for_test(4));
    let checked = check(&bench, &carried, &town()).unwrap();
    let pouch = product_item(&checked, carried.creature).unwrap();
    assert_eq!(pouch.kind, ItemKind::Pouch);
    let order = bench.order(1, &town()).unwrap();
    assert_eq!(step_seconds(&order, &skills()).len(), 2);
    let away = check(&bench, &carried, &ShopNow::default());
    assert!(away.is_err(), "no tools carried, and no town's");
}

#[test]
fn tools_with_no_template_ask_for_one() {
    let bench = bench_of(&[Step::Tool(Tool::RoundKnife)]);
    let carried = carrying(Vec::new());
    assert_eq!(
        check(&bench, &carried, &town()).unwrap_err(),
        Unready::NoTemplate
    );
}

#[test]
fn the_vat_says_how_long_is_left() {
    let soaking = |ready, quality| Soaking {
        animal: "cattle".to_owned(),
        tannage: Material::Leather,
        grams: 500,
        quality,
        ready,
    };
    let line = hide_line(&soaking(1000 + 125, Some(Quality::Common)), 1000);
    assert!(line.ends_with("ready in 2 h 5 min"), "{line}");
    let line = hide_line(&soaking(900, Some(Quality::Common)), 1000);
    assert!(line.ends_with(": ready"), "{line}");
    assert!(hide_line(&soaking(900, None), 1000).contains("spoilt"));
}
