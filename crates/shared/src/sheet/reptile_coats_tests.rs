use super::*;
use crate::sheet::{Trait, young_coat};

#[test]
fn reptiles_have_colours_and_markings_of_their_own_and_no_young_coats() {
    use CreatureKind::{Crocodile, GiantLizard, Python, Tortoise, Viper};
    for kind in [Crocodile, GiantLizard, Tortoise, Viper, Python] {
        let coats = Trait::CoatColour.choices_for(kind);
        assert_eq!(Some(coats), reptile_coat(kind), "{kind:?}");
        assert!(!Trait::Markings.choices_for(kind).is_empty(), "{kind:?}");
        assert!(young_coat(kind).is_none(), "{kind:?}");
    }
}
