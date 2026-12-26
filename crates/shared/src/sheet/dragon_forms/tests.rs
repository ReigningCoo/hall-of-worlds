use super::*;
use crate::world::WorldSeed;

const DRAGON: CreatureKind = CreatureKind::Dragon;

#[test]
fn every_form_has_its_choice() {
    assert_eq!(FORMS.len(), DragonForm::ALL.len());
    for form in DragonForm::ALL {
        let look = Appearance::default().in_form(DRAGON, form);
        assert_eq!(look.dragon_form(DRAGON), Some(form));
    }
}

#[test]
fn only_a_kind_with_forms_has_one() {
    let horse = CreatureKind::Horse;
    let look = Appearance::default().in_form(horse, DragonForm::Wingless);
    assert_eq!(look, Appearance::default());
    assert_eq!(look.dragon_form(horse), None);
}

#[test]
fn a_planet_has_one_form_and_planets_differ() {
    let mut found = [0; 3];
    for seed in 0..300 {
        let pois = WorldSeed::new(seed).pois(None);
        let form = DragonForm::of_planet(pois);
        assert_eq!(form, DragonForm::of_planet(pois), "always the same");
        found[DragonForm::ALL.iter().position(|one| *one == form).unwrap()] += 1;
    }
    assert!(found.iter().all(|&count| count > 60), "{found:?}");
}
