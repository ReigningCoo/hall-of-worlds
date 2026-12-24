use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};

use super::broken_abilities;

#[test]
fn a_broken_sword_marks_attack_and_nothing_else() {
    let sword = Item::new(Id::for_test(1), ItemKind::Sword);
    let mut carried = Inventory {
        creature: CreatureKind::Human,
        worn: vec![sword],
        ..Default::default()
    };
    assert!(broken_abilities(&carried).is_empty());
    carried.worn[0].condition.now = 0;
    assert_eq!(broken_abilities(&carried), [Ability::Attack]);
}
