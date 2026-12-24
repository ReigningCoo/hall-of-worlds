use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Inventory, ItemKind, Quality};
use shared::item_form::{ItemOrder, make_item};
use shared::rng::Seed;

use super::broken_abilities;

#[test]
fn a_broken_sword_marks_attack_and_nothing_else() {
    let order = ItemOrder::plain(ItemKind::Sword, Quality::Common);
    let (id, seed) = (Id::for_test(1), Seed::new(1));
    let mut inside = || Id::for_test(2);
    let sword = make_item(&order, CreatureKind::Human, id, seed, None, &mut inside);
    let mut carried = Inventory {
        creature: CreatureKind::Human,
        worn: vec![sword],
        ..Default::default()
    };
    assert!(broken_abilities(&carried).is_empty());
    carried.worn[0].condition.now = 0;
    assert_eq!(broken_abilities(&carried), [Ability::Attack]);
}
