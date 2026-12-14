use super::*;
use crate::sheet::{Pattern, Trait};

#[test]
fn woodland_game_have_coats_and_markings_of_their_own() {
    use CreatureKind::{Boar, Deer, Fox, Hare};
    for kind in [Boar, Deer, Fox, Hare] {
        let coats = Trait::CoatColour.choices_for(kind);
        assert_eq!(Some(coats), wild_coat(kind), "{kind:?}");
        assert!(!Trait::Markings.choices_for(kind).is_empty(), "{kind:?}");
    }
    assert!(wild_coat(CreatureKind::Wolf).is_none());
    assert!(wild_coat(CreatureKind::Lion).is_some());
}

#[test]
fn only_fawns_piglets_cubs_and_calves_have_young_coats() {
    let (_, fawn) = young_coat(CreatureKind::Deer).unwrap();
    let (_, piglet) = young_coat(CreatureKind::Boar).unwrap();
    assert!(fawn.spots && !fawn.lines);
    assert!(piglet.lines && !piglet.spots);
    for kind in CreatureKind::ALL {
        if !matches!(
            kind,
            CreatureKind::Deer
                | CreatureKind::Boar
                | CreatureKind::Lion
                | CreatureKind::Bison
                | CreatureKind::Hyena
        ) {
            assert!(young_coat(kind).is_none(), "{kind:?}");
        }
    }
    // Grown ones are never spotted or lined.
    for kind in [CreatureKind::Deer, CreatureKind::Boar] {
        for choice in Trait::Markings.choices_for(kind) {
            if let Pattern::Marked(marks) = choice.pattern {
                assert!(!marks.spots && !marks.lines, "{kind:?}");
            }
        }
    }
}
