use std::collections::BTreeMap;

use super::*;
use crate::sheet::Trait;

/// Every kind of dragon.
const DRAGONS: [CreatureKind; 4] = [
    CreatureKind::Dragon,
    CreatureKind::Drake,
    CreatureKind::Wyrm,
    CreatureKind::Wyvern,
];

#[test]
fn every_dragons_coat_is_its_colours_hide() {
    for kind in DRAGONS {
        let coats = Trait::CoatColour.choices_for(kind);
        assert_eq!(coats.len(), colours(kind).unwrap().len(), "{kind:?}");
        for (at, coat) in coats.iter().enumerate() {
            let looks = Appearance(BTreeMap::from([(Trait::CoatColour, at as u8)]));
            let colours = looks.dragon(kind).unwrap();
            assert_eq!(coat.colour, Some(colours.hide), "{kind:?} {}", coat.name);
            assert_eq!(looks.skin(kind), Some(colours.hide));
        }
    }
}

#[test]
fn markings_are_the_same_in_every_colour_but_for_the_colour() {
    for kind in DRAGONS {
        for marking in 0..Trait::Markings.choices_for(kind).len() as u8 {
            let worn = |coat: u8| {
                let looks = [(Trait::CoatColour, coat), (Trait::Markings, marking)];
                let looks = Appearance(BTreeMap::from(looks));
                (looks.marks(kind).unwrap(), looks.dragon(kind).unwrap())
            };
            let (first, _) = worn(0);
            for coat in 0..colours(kind).unwrap().len() as u8 {
                let (marks, colours) = worn(coat);
                let colour = first.colour;
                assert_eq!(Marks { colour, ..marks }, first);
                assert!([colours.belly, colours.bands].contains(&marks.colour));
            }
        }
    }
}

#[test]
fn nothing_else_has_a_dragons_colours() {
    for kind in CreatureKind::ALL {
        let dragon = Appearance::default().dragon(kind).is_some();
        assert_eq!(dragon, DRAGONS.contains(&kind), "{kind:?}");
    }
}
