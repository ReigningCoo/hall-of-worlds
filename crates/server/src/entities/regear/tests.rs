//! A mob worked out again from new gear.

use shared::creature::CreatureKind;
use shared::item::{Inventory, ItemKind};

use super::super::archer::tests::bow_and_arrows;
use super::super::tests::CASTLE;
use crate::connections::tests::TestClient;

#[test]
fn a_mob_regeared_holds_wears_and_shoots_what_it_now_has() {
    let mut test = TestClient::new();
    test.send(&[CASTLE]);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = population.remake_for_test(0, CreatureKind::Goblin, (1, 1));
    let bare = Inventory {
        creature: CreatureKind::Goblin,
        size: CreatureKind::Goblin.def().inventory,
        ..Inventory::default()
    };
    mob.regear(&bare, 0);
    assert!(mob.archery.is_none());
    assert!(mob.shown.is_empty());
    let carrying = bow_and_arrows(12);
    mob.regear(&carrying, 0);
    assert!(mob.archery.as_ref().is_some_and(|archery| archery.ready()));
    assert!(mob.worn.iter().any(|item| item.kind == ItemKind::Bow));
    assert!(!mob.shown.is_empty(), "the bow isn't shown");
    mob.regear(&bare, 0);
    assert!(mob.archery.is_none(), "still shooting with nothing");
}
