use super::*;
use crate::sheet::{Pattern, Trait, young_coat};

#[test]
fn the_plains_kinds_have_coats_and_markings_of_their_own() {
    use CreatureKind::{Antelope, Bison, Elk, Hyena, Jackal, WildDog};
    for kind in [Antelope, Bison, Elk, Hyena, Jackal, WildDog] {
        let coats = Trait::CoatColour.choices_for(kind);
        assert_eq!(Some(coats), plains_coat(kind), "{kind:?}");
        assert!(!Trait::Markings.choices_for(kind).is_empty(), "{kind:?}");
    }
}

#[test]
fn hyenas_are_spotted_and_their_cubs_dark() {
    for choice in Trait::Markings.choices_for(CreatureKind::Hyena) {
        let Pattern::Marked(marks) = choice.pattern else {
            panic!("{}", choice.name);
        };
        assert!(marks.spots);
    }
    let (cub, _) = young_coat(CreatureKind::Hyena).unwrap();
    assert!(cub.iter().all(|&channel| channel < 80));
    assert!(young_coat(CreatureKind::Bison).is_some());
}
