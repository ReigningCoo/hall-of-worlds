//! Spells cast at an item (`SpellbookAsk::CastAtItem`, FAB menu on items
//! PR 2): Identify lands on that item alone, carried, worn or lying in
//! reach; Conceal hides it again; anything else is refused.

use shared::id::Id;
use shared::item::{Favour, Item, StackLimits};
use shared::protocol::{ClientMessage, ServerMessage, SpellbookAsk};
use shared::spell::{Effect, Spell, SpellKey, Step, Where};
use shared::vitals::Vital;

use super::elements_tests::{magician, on_self};
use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// Stores `spell` and casts it at `item`, letting ticks go by: everything
/// the player was told.
fn cast_at(test: &mut TestClient, spell: &Spell, item: Id) -> Vec<ServerMessage> {
    let skills = test.client.sheet.skills.clone();
    let book = &mut test.client.sheet.spellbook;
    let _ = book.store(spell.clone(), None, Some(&skills));
    test.client.sheet.vitals.fill();
    let ask = SpellbookAsk::CastAtItem {
        spell: SpellKey::of(spell),
        item,
    };
    let mut told = test.send(&[ClientMessage::Spellbook(ask)]);
    for _ in 0..80 {
        run(test, 1, false);
        told.extend(received(test));
    }
    told
}

/// A cursed copy of the first thing worn, given to carry as `id`.
fn carry_cursed(test: &mut TestClient, id: u128) -> Id {
    let mut item: Item = test.client.inventory.worn[0].clone();
    item.id = Id::for_test(id);
    item.favour = Some(Favour::Cursed);
    item.known = Default::default();
    let new_id = &mut shared::id::stand_ins();
    let given = (test.client.inventory).give(item, StackLimits::NONE, new_id);
    assert!(given.is_ok());
    Id::for_test(id)
}

fn identify() -> Spell {
    on_self(&[(Effect::Identify, 1)])
}

fn known(test: &TestClient, id: Id) -> bool {
    test.client
        .inventory
        .find(id)
        .expect("still carried")
        .known
        .favour
}

fn mana(test: &TestClient) -> shared::vitals::Points {
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    test.client.sheet.vitals.at(Vital::Mana, limits, tick)
}

#[test]
fn identify_finds_out_a_carried_curse_and_conceal_hides_it() {
    let mut test = magician();
    let ring = carry_cursed(&mut test, 80);
    let _ = cast_at(&mut test, &identify(), ring);
    assert!(known(&test, ring), "found out");
    assert!(!test.client.inventory.worn[0].known.favour, "nothing worn");
    let conceal = on_self(&[(Effect::Void, 1), (Effect::Identify, 1)]);
    let _ = cast_at(&mut test, &conceal, ring);
    assert!(!known(&test, ring), "hidden again");
}

#[test]
fn identify_lands_on_one_worn_thing_only() {
    let mut test = magician();
    for item in &mut test.client.inventory.worn {
        item.favour = Some(Favour::Cursed);
    }
    let first = test.client.inventory.worn[0].id;
    let _ = cast_at(&mut test, &identify(), first);
    assert!(test.client.inventory.worn[0].known.favour);
    let others = test.client.inventory.worn[1..].iter();
    assert!(others.clone().count() > 0, "a new character wears more");
    assert!(others.into_iter().all(|item| !item.known.favour));
}

#[test]
fn a_spell_with_a_where_passes_it_over_for_the_item() {
    let mut test = magician();
    let ring = carry_cursed(&mut test, 81);
    let touch = Step::at(Where::Touch, 1);
    let spell = Spell::new(vec![touch, Step::effects(&[(Effect::Identify, 1)])]);
    let _ = cast_at(&mut test, &spell, ring);
    assert!(known(&test, ring));
}

#[test]
fn identify_reaches_an_item_lying_in_reach() {
    let mut test = magician();
    let ring = carry_cursed(&mut test, 82);
    test.send(&[ClientMessage::DropItem { item: ring }]);
    assert!(test.client.inventory.find(ring).is_none());
    let _ = cast_at(&mut test, &identify(), ring);
    let lying = crate::ground::lying_stack(&test.client, &mut test.world, ring);
    assert!(lying.expect("still lying").known.favour);
}

#[test]
fn an_item_out_of_reach_or_a_spell_without_identify_is_refused() {
    let mut test = magician();
    let full = {
        test.client.sheet.vitals.fill();
        mana(&test)
    };
    let told = cast_at(&mut test, &identify(), Id::for_test(99));
    assert!(
        !told
            .iter()
            .any(|m| matches!(m, ServerMessage::AbilityStarted { .. }))
    );
    assert_eq!(mana(&test), full, "nothing paid");
    let ring = carry_cursed(&mut test, 83);
    let heal = on_self(&[(Effect::Heal, 1)]);
    let told = cast_at(&mut test, &heal, ring);
    assert!(
        !told
            .iter()
            .any(|m| matches!(m, ServerMessage::AbilityStarted { .. }))
    );
}
