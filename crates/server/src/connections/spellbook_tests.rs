//! The spellbook through a connected client (magic plan PR 4): a new
//! character's holds Heal; designs stored only when unlocked; renamed,
//! favourited and removed; every ask done answered with the sheet, one refused with why alone.

use shared::protocol::{ClientMessage, ServerMessage, SpellbookAsk};
use shared::skill::SkillId;
use shared::spell::{BookRefusal, DesignError, Effect, Spell, Step, Where, heal_spell};

use super::tests::TestClient;

/// Missile → Fire.
fn fire_missile() -> Spell {
    Spell::new(vec![
        Step::at(Where::Missile, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ])
}

fn ask(ask: SpellbookAsk) -> ClientMessage {
    ClientMessage::Spellbook(ask)
}

fn told_sheet(answers: &[ServerMessage]) -> bool {
    answers
        .iter()
        .any(|answer| matches!(answer, ServerMessage::Sheet(_)))
}

#[test]
fn a_new_character_knows_heal() {
    let test = TestClient::new();
    assert!(test.client.sheet.spellbook.knows(&heal_spell()));
}

#[test]
fn a_locked_design_is_refused_until_magic_unlocks_it() {
    let mut test = TestClient::new();
    let store = SpellbookAsk::Store {
        spell: fire_missile(),
        name: Some("Firebolt".to_owned()),
    };
    let answers = test.send(&[ask(store.clone())]);
    assert!(!told_sheet(&answers), "nothing changed");
    let why = BookRefusal::Design(DesignError::Locked(Where::Missile));
    assert!(
        answers
            .iter()
            .any(|a| matches!(a, ServerMessage::SpellbookRefused(w) if *w == why))
    );
    assert!(!test.client.sheet.spellbook.knows(&fire_missile()));
    let magic = SkillId::find("magic").unwrap();
    test.client.sheet.skills.set_percent(magic, 50);
    test.send(&[ask(store)]);
    let kept = test.client.sheet.spellbook.get(&fire_missile()).unwrap();
    assert_eq!(kept.name.as_deref(), Some("Firebolt"));
}

#[test]
fn renaming_favouring_and_removing() {
    let mut test = TestClient::new();
    let spell = heal_spell();
    test.send(&[
        ask(SpellbookAsk::Rename {
            spell: spell.clone(),
            name: Some("Mend".to_owned()),
        }),
        ask(SpellbookAsk::Favourite {
            spell: spell.clone(),
            favourite: true,
        }),
    ]);
    let kept = test.client.sheet.spellbook.get(&spell).unwrap();
    assert_eq!(kept.name.as_deref(), Some("Mend"));
    assert!(kept.favourite);
    test.send(&[ask(SpellbookAsk::Remove {
        spell: spell.clone(),
    })]);
    assert!(!test.client.sheet.spellbook.knows(&spell));
}

#[test]
fn replacing_a_spell_keeps_its_slot_on_the_bar() {
    use shared::ability::BarThing;
    use shared::spell::SpellKey;
    let mut test = TestClient::new();
    let heal = heal_spell();
    let slot = (test.client.action_bar).slot_of(BarThing::Spell(SpellKey::of(&heal)));
    assert!(slot.is_some(), "a new bar holds Heal");
    let light = Spell::new(vec![Step::effects(&[(Effect::Light, 1)])]);
    let answers = test.send(&[ask(SpellbookAsk::Replace {
        old: heal,
        spell: light.clone(),
        name: Some("Glow".to_owned()),
    })]);
    assert!(told_sheet(&answers));
    assert!(
        answers
            .iter()
            .any(|answer| matches!(answer, ServerMessage::ActionBar(_)))
    );
    let book = &test.client.sheet.spellbook;
    assert_eq!(book.get(&light).unwrap().name.as_deref(), Some("Glow"));
    let now = (test.client.action_bar).slot_of(BarThing::Spell(SpellKey::of(&light)));
    assert_eq!(now, slot);
}
