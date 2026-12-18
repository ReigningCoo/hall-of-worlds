//! What companions do with what is let go of on them (companions' home
//! plan PR 7).

use super::fed::{GivenUse, eaten_effects, given_use};
use super::{CompanionKind, CompanionRefusal};
use crate::creature::CreatureKind;
use crate::fruit::{APPLE, Fruits};
use crate::id::Id;
use crate::item::Item;
use crate::livestock::Livestock;
use crate::recipe::{dev_recipe, new_item as new_recipe};
use crate::rng::Seed;

fn apple() -> Item {
    let def = Fruits::built_in().get(APPLE).expect("the apple");
    crate::fruit::new_item(def, 1, Id::for_test(1), None)
}

fn egg() -> Item {
    let hen = Livestock::built_in().get("chicken").unwrap();
    crate::farmyard::new_egg(hen, 1, Id::for_test(2), None).unwrap()
}

fn recipe() -> Item {
    new_recipe(
        dev_recipe(None, Seed::new(1)).unwrap(),
        1,
        Id::for_test(3),
        None,
    )
}

#[test]
fn pets_eat_only_what_they_eat() {
    let (pet, wolf) = (CompanionKind::Pet, CreatureKind::Wolf);
    assert_eq!(given_use(pet, wolf, &egg()), Ok(GivenUse::Eat));
    assert_eq!(
        given_use(pet, wolf, &apple()),
        Err(CompanionRefusal::WontEat)
    );
    assert_eq!(
        given_use(pet, wolf, &recipe()),
        Err(CompanionRefusal::WontEat)
    );
}

#[test]
fn hirelings_eat_and_read_and_escortees_only_eat() {
    let human = CreatureKind::Human;
    let hireling = CompanionKind::Hireling;
    assert_eq!(given_use(hireling, human, &apple()), Ok(GivenUse::Eat));
    assert_eq!(given_use(hireling, human, &recipe()), Ok(GivenUse::Read));
    let escort = CompanionKind::Escort;
    assert_eq!(given_use(escort, human, &apple()), Ok(GivenUse::Eat));
    assert_eq!(
        given_use(escort, human, &recipe()),
        Err(CompanionRefusal::NotHireling)
    );
}

#[test]
fn eating_an_apple_gives_its_effects() {
    assert!(!eaten_effects(&apple(), CreatureKind::Human, 0).is_empty());
    assert!(!eaten_effects(&egg(), CreatureKind::Wolf, 0).is_empty());
}
