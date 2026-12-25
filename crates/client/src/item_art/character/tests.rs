use super::*;

/// Every kind shows its body, even with nothing on: animals bare, people and taurs as
/// characters.
#[test]
fn every_kind_has_a_look_bare() {
    for kind in CreatureKind::ALL {
        let look = character_look(
            kind,
            shared::gender::Gender::default(),
            &Appearance::default(),
            &[],
        );
        assert_eq!(look.is_some(), Layout::of(kind).is_some(), "{kind:?}");
    }
}

#[test]
fn animals_are_their_bare_bodies_and_centaurs_characters() {
    for kind in [CreatureKind::Chicken, CreatureKind::Horse] {
        let look = character_look(
            kind,
            shared::gender::Gender::default(),
            &Appearance::default(),
            &[],
        );
        assert!(matches!(look, Some(Look::Body { .. })), "{kind:?}");
    }
    let centaur = character_look(
        CreatureKind::Centaur,
        shared::gender::Gender::default(),
        &Appearance::default(),
        &[],
    );
    assert!(matches!(centaur, Some(Look::Character { .. })));
}

#[test]
fn a_portrait_shows_the_characters_own_gender() {
    let (kind, looks) = (CreatureKind::Dwarf, Appearance::default());
    let portrait = |gender| portrait_look(kind, gender, &looks, &[]);
    for gender in [Gender::Neutral, Gender::Male, Gender::Female] {
        let same = character_look(kind, gender, &looks, &[]).map(Box::new);
        assert_eq!(portrait(gender), same.map(Look::Portrait), "{gender:?}");
    }
    // A dwarf has a beard unless she is a woman.
    assert_ne!(portrait(Gender::Female), portrait(Gender::Neutral));
}
