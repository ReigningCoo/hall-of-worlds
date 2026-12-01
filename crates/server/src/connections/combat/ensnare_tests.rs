//! Chains and whips ensnaring on the server (blunt weapons plan PR 8): a
//! chain weapon's blow trips or slows the mob it strikes, as bolas do; a
//! club's doesn't.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::{ItemForm, give_form};
use shared::protocol::ClientMessage;
use shared::ranged::Tangle;

use super::tests::{beside, run};
use crate::connections::tests::TestClient;
use crate::entities::is_tangled;
use crate::ids::new_id;

/// Holds a new weapon of `kind` and strikes `mob` once with it.
fn strike_with(test: &mut TestClient, mob: Id, kind: ItemKind) {
    let mut weapon = Item::new(new_id(), kind);
    give_form(&mut weapon, None, &mut new_id);
    let snares = match &weapon.form {
        Some(ItemForm::Blunt(form)) => form.snare().is_some(),
        _ => false,
    };
    assert_eq!(snares, kind == ItemKind::ChainWeapon, "{kind:?}");
    let id = weapon.id;
    let given = (test.client.inventory).give(weapon, StackLimits::NONE, &mut new_id);
    assert!(given.is_ok());
    test.client.inventory.wear(id).expect("held");
    test.send(&[ClientMessage::UseAbility {
        ability: Ability::Attack,
        target: Some(mob),
    }]);
    run(test, 20, false);
}

fn tangled(test: &mut TestClient, mob: Id) -> bool {
    let at = test.client.visit.as_ref().expect("on a level").population();
    [Tangle::Tripped, Tangle::Slowed]
        .into_iter()
        .any(|tangle| is_tangled(&mut test.world, at, mob, tangle))
}

#[test]
fn a_chain_weapon_ensnares_the_mob_it_strikes() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    strike_with(&mut test, mob, ItemKind::ChainWeapon);
    assert!(
        super::tests::mob_health(&test, mob).is_some(),
        "still alive"
    );
    assert!(tangled(&mut test, mob));
}

#[test]
fn a_club_ensnares_nothing() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    strike_with(&mut test, mob, ItemKind::Club);
    assert!(
        super::tests::mob_health(&test, mob).is_some(),
        "still alive"
    );
    assert!(!tangled(&mut test, mob));
}
