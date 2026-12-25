//! What a companion carries decays as its owner plays, on its level and off
//! it.

use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::fruit::{APPLE, Fruits};
use shared::id::Id;
use shared::item::{Inventory, ItemKind};
use shared::rng::Seed;

use super::tests::{kept, mob};
use super::{Rolled, age_gear, give};
use crate::connections::tests::TestClient;

/// Long enough for any fruit to rot, in seconds.
const AGES: u32 = 400 * 24 * 60 * 60;

/// A player in a castle with a hireling beside them carrying an apple.
fn with_an_apple() -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    kept(&mut test);
    let (place, _) = test.world.escortee_at(id).expect("on the level");
    let def = Fruits::built_in().get(APPLE).expect("the apple");
    let apple = shared::fruit::new_item(def, 1, Id::for_test(700), None);
    assert!(test.world.put_back_on_companion(place, id, apple).is_ok());
    kept(&mut test);
    (test, id)
}

/// The food in `gear`, each with its clock.
fn food(gear: &Inventory) -> Vec<shared::item::Item> {
    let mut all = gear.clone().spilled();
    all.retain(|item| item.kind == ItemKind::Fruit);
    all
}

fn saved(test: &TestClient) -> Inventory {
    let save = &test.client.companions.kept[0].save;
    save.gear.clone().expect("it keeps its gear")
}

#[test]
fn what_it_carries_decays_on_its_level() {
    let (mut test, id) = with_an_apple();
    let fresh = food(&saved(&test));
    assert_eq!(fresh.len(), 1);
    age_gear(&mut test.client, &mut test.world, AGES, 0);
    assert_ne!(food(&saved(&test)), fresh, "saved so");
    let mob = mob(&test, id).unwrap();
    let held = mob.companion().unwrap().gear.clone().unwrap();
    assert_eq!(food(&held), food(&saved(&test)), "and on it");
}

#[test]
fn what_it_carries_decays_held_off_the_levels() {
    let (mut test, id) = with_an_apple();
    let fresh = food(&saved(&test));
    assert!(crate::sites::put_out(&mut test.client, &mut test.world));
    kept(&mut test);
    assert!(mob(&test, id).is_none());
    age_gear(&mut test.client, &mut test.world, AGES, 0);
    assert_ne!(food(&saved(&test)), fresh);
}
