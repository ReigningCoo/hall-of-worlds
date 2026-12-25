//! Casting a design as it is (the spell design panel's Cast): kept in the book
//! or not, by the same checks as a spell in the book.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::{ClientMessage, ServerMessage, SpellbookAsk};
use shared::spell::{Effect, Spell, Step, Where, heal_spell};

use super::tests::beside;
use crate::connections::tests::TestClient;

fn cast_design(spell: &Spell, target: Option<Id>) -> ClientMessage {
    ClientMessage::Spellbook(SpellbookAsk::CastDesign {
        spell: spell.clone(),
        target,
    })
}

fn started(answers: &[ServerMessage]) -> bool {
    answers.iter().any(|message| {
        matches!(
            message,
            ServerMessage::AbilityStarted {
                who: None,
                ability: Ability::Magic,
                ..
            }
        )
    })
}

#[test]
fn a_design_not_in_the_book_is_cast() {
    let (mut test, _) = beside(CreatureKind::Dwarf);
    let book = &mut test.client.sheet.spellbook;
    book.remove(&heal_spell()).unwrap();
    assert!(
        book.by_key(shared::spell::SpellKey::of(&heal_spell()))
            .is_none()
    );
    assert!(started(&test.send(&[cast_design(&heal_spell(), None)])));
}

#[test]
fn a_design_the_skills_dont_allow_is_refused() {
    // With no Magic, no where is unlocked yet.
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    let touch = Spell::new(vec![
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Heal, 1)]),
    ]);
    assert!(shared::spell::check(&touch, Some(&test.client.sheet.skills)).is_err());
    assert!(!started(&test.send(&[cast_design(&touch, Some(mob))])));
}

/// A master of Magic, asking for a Light on themselves, then for one with a
/// Touch and another Light after it: whether each began.
fn light_then_touch(test: &mut TestClient) -> [bool; 2] {
    test.client.sheet.skills.set_all(100);
    test.client.sheet.vitals.fill();
    let light = || Step::effects(&[(Effect::Light, 1)]);
    let later = Spell::new(vec![light(), Step::at(Where::Touch, 1), light()]);
    let refused = started(&test.send(&[cast_design(&later, None)]));
    let alone = Spell::new(vec![light()]);
    [started(&test.send(&[cast_design(&alone, None)])), refused]
}

#[test]
fn a_where_after_an_effect_is_refused_in_the_inn() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    assert!(crate::sites::in_inn(&test.client));
    assert_eq!(light_then_touch(&mut test), [true, false]);
}

#[test]
fn a_where_after_an_effect_is_refused_off_levels() {
    let mut test = TestClient::new();
    assert!(test.client.visit.is_none());
    assert_eq!(light_then_touch(&mut test), [true, false]);
}
