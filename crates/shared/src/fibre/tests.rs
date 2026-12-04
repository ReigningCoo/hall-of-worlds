use super::*;
use crate::id::Id;
use crate::item::{ItemKind, Quality};
use crate::livestock::Livestock;
use crate::material::Material;
use crate::rng::Seed;
use crate::stock::{Stock, StockForm, dev_stock, new_item};
use crate::value;

#[test]
fn every_fibre_is_in_order_with_a_unique_key() {
    for (at, fibre) in Fibre::ALL.into_iter().enumerate() {
        assert_eq!(fibre as usize, at, "{fibre:?}");
        assert_eq!(Fibre::of_key(fibre.key()), Some(fibre));
    }
    assert_eq!(Fibre::of_key("nothing"), None);
}

#[test]
fn every_fibre_spins_into_a_thread_and_comes_from_a_kept_animal_or_a_plant() {
    for fibre in Fibre::ALL {
        assert!(Stock::Thread.takes(fibre.thread()), "{fibre:?}");
        if let Some(animal) = fibre.animal() {
            assert!(Livestock::built_in().get(animal).is_some(), "{animal}");
        }
    }
    for thread in Stock::Thread.materials() {
        assert!(Fibre::of_thread(thread).count() > 0, "{thread:?}");
    }
}

#[test]
fn the_research_traits() {
    assert!(Fibre::SheepWool.fulls() && Fibre::SheepWool.felts());
    assert!(!Fibre::Flax.fulls() && !Fibre::Cotton.felts());
    assert_eq!(Fibre::Ramie.spins(), Ease::Hard);
    assert_eq!(Fibre::Flax.weaves(), Ease::Hard);
    assert_eq!(Fibre::Mohair.dyes(), Ease::Exceptional);
    assert_eq!(Fibre::Hemp.dyes(), Ease::Hard);
}

fn fibre(fibre: Fibre, grams: u32) -> crate::item::Item {
    let form = StockForm {
        stock: Stock::Fibre,
        material: fibre.thread(),
        source: Some(fibre.key().to_owned()),
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::stand_in(1), None)
}

#[test]
fn raw_fibre_is_stock_named_for_its_fibre() {
    let wool = fibre(Fibre::SheepWool, 500);
    assert_eq!(wool.kind, ItemKind::Fibre);
    assert!(wool.kind.is_stock());
    assert_eq!(wool.name(), "Sheep's Wool");
    assert_eq!(wool.stock().unwrap().fibre(), Some(Fibre::SheepWool));
    assert_eq!(wool.own_weight(), 500);
    assert_eq!(fibre(Fibre::SilkCocoons, 4000).shape().cells().count(), 4);
}

#[test]
fn raw_fibre_is_worth_less_than_its_thread() {
    for fibre_kind in Fibre::ALL {
        let raw = value::each(&fibre(fibre_kind, 1000));
        let thread_form = dev_stock(Stock::Thread, Some(fibre_kind.thread()), Seed::new(1));
        let mut form = thread_form.unwrap();
        form.grams = 1000;
        let thread = new_item(form, Quality::Common, Id::stand_in(2), None);
        assert!(0 < raw && raw < value::each(&thread), "{fibre_kind:?}");
    }
}

#[test]
fn give_item_rolls_a_fibre_of_the_thread_asked_for() {
    for seed in 0..40 {
        let form = dev_stock(Stock::Fibre, Some(Material::Wool), Seed::new(seed)).unwrap();
        let fibre = form.fibre().expect("a fibre");
        assert_eq!(fibre.thread(), Material::Wool);
        assert_eq!(form.grams, Stock::Fibre.usual_grams());
    }
    assert!(dev_stock(Stock::Fibre, Some(Material::Felt), Seed::new(1)).is_err());
}
