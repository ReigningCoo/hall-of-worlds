use super::*;
use crate::sheet::{Pattern, Trait, young_coat};

#[test]
fn predators_have_coats_and_markings_of_their_own() {
    use CreatureKind::{Bear, Leopard, Lion, Lynx, Tiger};
    for kind in [Bear, Leopard, Lion, Lynx, Tiger] {
        let coats = Trait::CoatColour.choices_for(kind);
        assert_eq!(Some(coats), predator_coat(kind), "{kind:?}");
        assert!(!Trait::Markings.choices_for(kind).is_empty(), "{kind:?}");
    }
}

#[test]
fn tigers_are_striped_and_leopards_rosetted() {
    let marks = |kind| {
        Trait::Markings
            .choices_for(kind)
            .iter()
            .filter_map(|choice| match choice.pattern {
                Pattern::Marked(marks) => Some(marks),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(marks(CreatureKind::Tiger).iter().all(|m| m.stripes));
    assert!(marks(CreatureKind::Leopard).iter().all(|m| m.rosettes));
    // A tortoise's pale plates and a python's blotches are drawn as rosettes
    // too.
    for kind in CreatureKind::ALL {
        use CreatureKind::{Leopard, Python, Tortoise};
        if !matches!(kind, Leopard | Python | Tortoise) {
            assert!(marks(kind).iter().all(|m| !m.rosettes), "{kind:?}");
        }
    }
}

#[test]
fn lion_cubs_are_spotted() {
    let (_, cub) = young_coat(CreatureKind::Lion).unwrap();
    assert!(cub.spots);
}
