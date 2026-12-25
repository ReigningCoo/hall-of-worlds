use super::*;
use crate::skill::Skills;
use crate::spell::Filters;

/// Missile → Fire.
fn fire_missile() -> Spell {
    Spell::new(vec![
        Step::at(Where::Missile, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ])
}

fn spell_of(effect: Effect) -> Spell {
    Spell::new(vec![Step::effects(&[(effect, 1)])])
}

fn designs(book: &Spellbook) -> Vec<Spell> {
    book.iter().map(|kept| kept.spell.clone()).collect()
}

#[test]
fn a_new_book_holds_heal_and_healing_missile() {
    let book = Spellbook::default();
    assert_eq!(designs(&book), vec![heal_spell(), healing_missile()]);
    assert_eq!(book.get(&heal_spell()).unwrap().name, None);
}

#[test]
fn an_older_sheet_loads_with_heal() {
    let book: Spellbook = ron::from_str("(spells: [])").unwrap();
    assert!(book.is_empty());
    #[derive(serde::Deserialize)]
    struct Holder {
        #[serde(default)]
        book: Spellbook,
    }
    let holder: Holder = ron::from_str("()").unwrap();
    assert!(holder.book.knows(&heal_spell()));
}

#[test]
fn stored_spells_go_first_and_never_twice() {
    let mut book = Spellbook::default();
    let skills = Skills::default();
    book.store(spell_of(Effect::Fire), Some("Burn"), Some(&skills))
        .unwrap();
    let order = vec![spell_of(Effect::Fire), heal_spell(), healing_missile()];
    assert_eq!(designs(&book), order);
    assert_eq!(
        book.get(&spell_of(Effect::Fire)).unwrap().name.as_deref(),
        Some("Burn")
    );
    assert_eq!(
        book.store(heal_spell(), None, Some(&skills)),
        Err(BookRefusal::Known)
    );
}

#[test]
fn designs_are_checked() {
    let mut book = Spellbook::empty();
    let refused = book.store(fire_missile(), None, Some(&Skills::default()));
    assert_eq!(
        refused,
        Err(BookRefusal::Design(DesignError::Locked(Where::Missile)))
    );
    assert_eq!(
        book.store(Spell::default(), None, None),
        Err(BookRefusal::Design(DesignError::Empty))
    );
    assert!(book.is_empty());
}

#[test]
fn a_full_book_refuses_more() {
    let mut book = Spellbook::empty();
    for count in 1..=MOST_SPELLS as u8 {
        let spell = Spell::new(vec![Step::effects(&[(Effect::Heal, count)])]);
        book.store(spell, None, None).unwrap();
    }
    let one_more = spell_of(Effect::Fire);
    assert_eq!(book.store(one_more, None, None), Err(BookRefusal::Full));
}

#[test]
fn favourites_are_listed_first() {
    let mut book = Spellbook::default();
    book.store(spell_of(Effect::Fire), None, None).unwrap();
    book.store(spell_of(Effect::Water), None, None).unwrap();
    book.set_favourite(&heal_spell(), true).unwrap();
    let order = vec![
        heal_spell(),
        spell_of(Effect::Water),
        spell_of(Effect::Fire),
        healing_missile(),
    ];
    assert_eq!(designs(&book), order);
    book.set_favourite(&heal_spell(), false).unwrap();
    assert_eq!(designs(&book)[2], heal_spell());
    let missing = book.set_favourite(&fire_missile(), true);
    assert_eq!(missing, Err(BookRefusal::NotInBook));
}

#[test]
fn renaming_and_removing() {
    let mut book = Spellbook::default();
    book.rename(&heal_spell(), Some("  Mend  ")).unwrap();
    assert_eq!(
        book.get(&heal_spell()).unwrap().name.as_deref(),
        Some("Mend")
    );
    book.rename(&heal_spell(), Some("   ")).unwrap();
    assert_eq!(book.get(&heal_spell()).unwrap().name, None);
    let long = "x".repeat(LONGEST_NAME + 1);
    assert_eq!(
        book.rename(&heal_spell(), Some(&long)),
        Err(BookRefusal::BadName)
    );
    assert_eq!(
        book.rename(&heal_spell(), Some("a\nb")),
        Err(BookRefusal::BadName)
    );
    let removed = book.remove(&heal_spell()).unwrap();
    assert_eq!(removed.spell, heal_spell());
    assert!(!book.knows(&heal_spell()));
    assert_eq!(book.len(), 1);
    assert_eq!(book.remove(&heal_spell()), Err(BookRefusal::NotInBook));
}

#[test]
fn replacing_keeps_the_place_and_favourite_and_refuses_another_kept_spell() {
    let mut book = Spellbook::default();
    book.set_favourite(&healing_missile(), true).unwrap();
    let light = spell_of(Effect::Light);
    book.replace(&healing_missile(), light.clone(), Some("Glow"), None)
        .unwrap();
    let kept = book.get(&light).unwrap();
    assert!(kept.favourite);
    assert_eq!(kept.name.as_deref(), Some("Glow"));
    assert!(!book.knows(&healing_missile()));
    assert_eq!(book.len(), 2);
    // Only the name changed: allowed.
    book.replace(&light, light.clone(), None, None).unwrap();
    assert_eq!(book.get(&light).unwrap().name, None);
    // Onto a design kept already: refused, nothing changed.
    let refused = book.replace(&light, heal_spell(), None, None);
    assert_eq!(refused, Err(BookRefusal::Known));
    let gone = book.replace(&fire_missile(), light, None, None);
    assert_eq!(gone, Err(BookRefusal::NotInBook));
}

#[test]
fn designs_breaking_the_rules_are_dropped_and_locked_ones_kept() {
    let mut book = Spellbook::empty();
    let crowded = Spell::new(vec![Step::effects(&[(Effect::Light, 1); 101])]);
    for spell in [crowded, fire_missile(), heal_spell()] {
        book.put_first(spell, None).unwrap();
    }
    book.drop_broken();
    assert_eq!(book.len(), 2);
    assert!(book.knows(&fire_missile()), "only locked");
}

#[test]
fn a_kept_self_missile_stays_but_is_not_castable() {
    let me = Filters {
        caster: true,
        ..Filters::NONE
    };
    let spell = Spell::new(vec![
        Step::filtered(Where::Missile, 1, me),
        Step::effects(&[(Effect::Heal, 1)]),
    ]);
    let mut book = Spellbook::empty();
    book.put_first(spell.clone(), None).unwrap();
    book.drop_broken();
    assert!(book.knows(&spell), "kept, to be put right");
    let wrong = DesignError::SelfMisses(Where::Missile);
    assert_eq!(check(&spell, None), Err(wrong));
    // Nor can it be saved again as it is.
    let mut other = Spellbook::empty();
    let refused = other.store(spell, None, None);
    assert_eq!(refused, Err(BookRefusal::Design(wrong)));
}
