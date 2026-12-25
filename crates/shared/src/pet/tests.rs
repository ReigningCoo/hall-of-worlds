use super::*;
use crate::climate::Biome;
use crate::id::Id;
use crate::item::{ItemCategory, ItemKind};
use crate::livestock::Livestock;
use crate::rng::Seed;
use crate::shop::sells;
use crate::site::BuildingKind;

#[test]
fn every_biome_sells_some_pet_and_it_is_kept_there_when_any_is() {
    for biome in Biome::ALL {
        let kept_here = Livestock::built_in()
            .iter()
            .any(|def| sold(def) && def.kept.contains(&biome));
        for n in 0..40 {
            let def = animal_for(biome, Seed::new(n)).expect("some pet");
            assert!(sold(def));
            if kept_here {
                assert!(def.kept.contains(&biome), "{} in {biome:?}", def.key);
            }
        }
    }
}

#[test]
fn insects_and_animals_without_a_creature_are_never_sold() {
    let sold_keys: Vec<_> = Livestock::built_in()
        .iter()
        .filter(|def| sold(def))
        .map(|def| def.key.as_str())
        .collect();
    assert!(!sold_keys.contains(&"honeybee"));
    assert!(!sold_keys.contains(&"silkworm"));
    assert!(sold_keys.contains(&"rabbit"));
    assert!(sold_keys.contains(&"horse"));
}

#[test]
fn a_pet_item_names_itself_by_its_animal_and_keeps_its_seed() {
    let rabbit = Livestock::built_in().get("rabbit").unwrap();
    let id = Id::for_test(7);
    let item = new_pet(rabbit, id, None).unwrap();
    assert_eq!(item.kind, ItemKind::Pet);
    assert_eq!(item.kind.category(), ItemCategory::Other);
    assert_eq!(item.name(), "Rabbit");
    let pet = item.pet().unwrap();
    assert_eq!(pet.seed, id.seed());
    assert_eq!(Some(pet.creature), rabbit.kind);
    assert!(crate::name::checked(&pet.name).is_ok(), "{}", pet.name);
    assert_eq!(item.quality, None);
}

#[test]
fn a_pet_for_sale_weighs_what_its_animal_does() {
    for def in Livestock::built_in().iter().filter(|def| sold(def)) {
        let item = new_pet(def, Id::for_test(1), None).unwrap();
        let creature = def.kind.expect("a creature").def();
        assert_eq!(item.total_weight(), creature.weight, "{}", def.key);
    }
}

#[test]
fn every_animal_sold_has_a_worth_of_its_own_and_values_follow_it() {
    for def in Livestock::built_in().iter().filter(|def| sold(def)) {
        assert!(
            super::price::WORTH.iter().any(|(key, _)| *key == def.key),
            "{} has no worth",
            def.key
        );
        let item = new_pet(def, Id::for_test(1), None).unwrap();
        assert_eq!(crate::value::each(&item), fine(&def.key));
    }
    assert!(copper("horse") > copper("rabbit"));
}

#[test]
fn an_inn_sells_pets_and_a_tavern_does_not() {
    let has_pet = |kind| sells(kind).iter().any(|&(item, _)| item == ItemKind::Pet);
    assert!(has_pet(BuildingKind::Inn));
    assert!(!has_pet(BuildingKind::Tavern));
}

#[test]
fn a_shop_makes_a_pet_of_an_animal_kept_near_the_town() {
    let mut item = crate::item::Item::new(Id::for_test(9), ItemKind::Pet);
    crate::shop::give_stock_form(BuildingKind::Inn, &mut item, &mut || Id::for_test(10))
        .expect("an inn can make one");
    let habitat = crate::mob::Habitat {
        biome: Biome::Grassland,
        metres: 0,
        celsius: 15,
    };
    crate::produce::suit_to_place(&mut item, &habitat, crate::produce::Source::Grown);
    let pet = item.pet().expect("an animal");
    let def = Livestock::built_in().get(&pet.animal).unwrap();
    assert!(def.kept.contains(&Biome::Grassland));
}
