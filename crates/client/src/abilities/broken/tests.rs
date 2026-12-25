use shared::ability::Ability;
use shared::blade::Hands;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Inventory, ItemKind, Quality};
use shared::item_form::{ItemForm, ItemOrder, make_item};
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

#[test]
fn a_broken_axe_marks_felling_and_kindling_unless_another_works() {
    let axe = |n: u128| {
        let order = ItemOrder::plain(ItemKind::Axe, Quality::Common);
        let (id, seed) = (Id::for_test(n), Seed::new(1));
        let mut inside = || Id::for_test(100 + n);
        let mut axe = make_item(&order, CreatureKind::Human, id, seed, None, &mut inside);
        if let Some(ItemForm::Blade(form)) = &mut axe.form {
            form.hands = Hands::One;
        }
        axe
    };
    let mut carried = Inventory {
        creature: CreatureKind::Human,
        worn: vec![axe(1)],
        ..Default::default()
    };
    assert!(broken_abilities(&carried).is_empty());
    carried.worn[0].condition.now = 0;
    let marked = broken_abilities(&carried);
    assert!(marked.contains(&Ability::FellTree), "{marked:?}");
    assert!(marked.contains(&Ability::CutKindling), "{marked:?}");
    carried.worn.push(axe(2));
    let marked = broken_abilities(&carried);
    assert!(!marked.contains(&Ability::FellTree), "{marked:?}");
    assert!(!marked.contains(&Ability::CutKindling), "{marked:?}");
}
