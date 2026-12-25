use super::*;
use crate::id::Id;
use crate::item::{Item, ItemCategory, Quality, StackLimits};
use crate::item_form::{Field, ItemForm, Refused, RollRequest, give_form_to};
use crate::livestock::{Carcass, Cure};
use crate::material::Material;
use crate::rng::Seed;

fn piece(material: Material, grams: u32, quality: Quality, n: u128) -> Item {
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
    new_item(form, quality, Id::for_test(n), None)
}

fn grams(item: &Item) -> u32 {
    item.stock().unwrap().grams
}

#[test]
fn every_stock_is_its_own_kind_of_material() {
    for stock in Stock::ALL {
        assert_eq!(Stock::of(stock.kind()), Some(stock));
        assert_eq!(stock.kind().category(), ItemCategory::Materials);
        assert!(!stock.materials().is_empty(), "{stock:?}");
        assert!(stock.usual_grams() <= stock.most_grams());
        for (material, _) in shop::kept(stock) {
            assert!(stock.takes(*material), "{stock:?} {material:?}");
        }
    }
    assert_eq!(Stock::of(crate::item::ItemKind::Log), None);
}

#[test]
fn pieces_grow_in_cells_as_they_grow_in_grams() {
    for stock in Stock::ALL {
        let mut cells = 0;
        for grams in (100..=stock.most_grams()).step_by(100) {
            let now = stock.shape(grams).cells().count();
            assert!(now >= cells, "{stock:?} at {grams} g");
            cells = now;
        }
    }
}

#[test]
fn names_say_what_and_of_what() {
    let ingot = piece(Material::Iron, 1000, Quality::Common, 1);
    assert_eq!(ingot.stock().unwrap().name(), "Iron Ingot");
    let animal = hide_animals(Material::Suede)[0];
    let suede = dev_stock(Stock::Leather, Some(Material::Suede), Seed::new(1)).unwrap();
    assert!(suede.source.is_some());
    let name = suede.name();
    assert!(
        name.ends_with(" Suede") && name.len() > " Suede".len(),
        "{name}"
    );
    let cow = StockForm {
        source: Some(animal.to_owned()),
        ..suede
    };
    assert!(cow.name().chars().next().unwrap().is_uppercase());
    let plank = dev_stock(Stock::Plank, Some(Material::Oak), Seed::new(2)).unwrap();
    assert_eq!(plank.name(), "Oak Plank");
    let thread = dev_stock(Stock::Thread, Some(Material::Wool), Seed::new(3)).unwrap();
    assert_eq!(thread.name(), "Wool Thread");
}

#[test]
fn fur_comes_only_from_pelts() {
    let furs = hide_animals(Material::Fur);
    assert!(!furs.is_empty());
    assert!(furs.len() < hide_animals(Material::Leather).len());
    for key in furs {
        let hide = Carcass::of_key(key).unwrap().hide.unwrap();
        assert_eq!(hide.cure, Cure::Pelt, "{key}");
    }
}

#[test]
fn give_item_makes_what_is_asked_or_refuses() {
    for stock in Stock::ALL {
        for (n, material) in stock.materials().into_iter().enumerate() {
            let mut item = Item::new(Id::for_test(n as u128), stock.kind());
            let request = RollRequest {
                material: Some(material),
                ..RollRequest::NONE
            };
            give_form_to(&mut item, None, Seed::new(n as u64), &request, &mut || {
                Id::NOBODY
            })
            .unwrap();
            let form = item.stock().unwrap();
            assert_eq!((form.stock, form.material), (stock, material));
            assert_eq!(item.own_weight(), stock.usual_grams());
            assert_eq!(
                form.source.is_some(),
                matches!(stock, Stock::Leather | Stock::Fibre | Stock::Glass)
            );
            assert_eq!(form.weave.is_some(), stock == Stock::Cloth);
        }
    }
    let wrong = dev_stock(Stock::Ingot, Some(Material::Oak), Seed::new(1));
    assert_eq!(wrong, Err(Refused(Field::Material)));
}

#[test]
fn pieces_alike_join_while_their_cells_stay_the_same() {
    let limits = StackLimits::default();
    let mut first = piece(Material::Iron, 1000, Quality::Common, 1);
    let second = piece(Material::Iron, 800, Quality::Common, 2);
    assert_eq!(limits.room(&first, &second), 1);
    first.put_on(second);
    assert_eq!((grams(&first), first.count()), (1800, 1));
    // A third would make it two cells long.
    let third = piece(Material::Iron, 1000, Quality::Common, 3);
    assert_eq!(limits.room(&first, &third), 0);
    let finer = piece(Material::Iron, 100, Quality::Rare, 4);
    let steel = piece(Material::Steel, 100, Quality::Common, 5);
    assert_eq!(limits.room(&first, &finer), 0);
    assert_eq!(limits.room(&first, &steel), 0);
    assert_eq!(limits.most_of(&first), 1);
}

#[test]
fn taking_grams_leaves_a_smaller_piece() {
    let mut whole = piece(Material::Bronze, 1000, Quality::Uncommon, 1);
    let taken = take_grams(&mut whole, 300, Id::for_test(9)).unwrap();
    assert_eq!((grams(&whole), grams(&taken)), (700, 300));
    assert_eq!(taken.id, Id::for_test(9));
    assert_eq!(taken.quality, Some(Quality::Uncommon));
    assert!(take_grams(&mut whole, 700, Id::for_test(10)).is_none());
    assert!(take_grams(&mut whole, 0, Id::for_test(10)).is_none());
    assert!(matches!(whole.form, Some(ItemForm::Stock(_))));
}

#[test]
fn worth_goes_by_weight_and_material() {
    let small = piece(Material::Iron, 1000, Quality::Common, 1);
    let large = piece(Material::Iron, 2000, Quality::Common, 2);
    let silver = piece(Material::Silver, 1000, Quality::Common, 3);
    let value = crate::value::each;
    assert!(value(&small) > 0);
    assert!(value(&large) > value(&small));
    assert!(value(&silver) > value(&large));
}

#[test]
fn glass_comes_in_a_colour_and_clay_in_a_body() {
    let glass = dev_stock(Stock::Glass, None, Seed::new(3)).unwrap();
    assert_eq!(glass.material, Material::Glass);
    let colour = glass.glass_colour().expect("a colour");
    assert_eq!(glass.name(), format!("{} Glass", colour.name()));
    let clay = dev_stock(Stock::Clay, Some(Material::Stoneware), Seed::new(3)).unwrap();
    assert_eq!(clay.name(), "Stoneware Clay");
    assert_eq!(
        dev_stock(Stock::Clay, Some(Material::Glass), Seed::new(3)),
        Err(Refused(Field::Material))
    );
}

#[test]
fn what_is_made_comes_in_pieces_no_heavier_than_may_be() {
    let form = StockForm {
        stock: Stock::Thread,
        ..piece(Material::Wool, 1805, Quality::Common, 1)
            .stock()
            .unwrap()
            .clone()
    };
    let ids = &mut crate::id::stand_ins();
    let made = new_pieces(&form, Quality::Rare, None, ids);
    assert_eq!(made.iter().map(grams).collect::<Vec<_>>(), [1000, 805]);
    assert!(
        made.iter()
            .all(|piece| piece.quality == Some(Quality::Rare))
    );
    assert_ne!(made[0].id, made[1].id);
    let none = StockForm { grams: 0, ..form };
    assert!(new_pieces(&none, Quality::Rare, None, ids).is_empty());
}
