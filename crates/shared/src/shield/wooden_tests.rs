//! Wooden shields as Woodwork makes them (woodwork plan PR 9).

use super::*;
use crate::creature::Size;
use crate::material::Material;
use crate::rng::Seed;

#[test]
fn wooden_shields_are_wholly_of_the_wood_asked() {
    let mut rng = Seed::new(7).rng();
    for _ in 0..500 {
        let shield = roll_wooden(&mut rng, Size::Medium, Material::Pine).unwrap();
        assert!(shield.is_all_wood(), "{shield:?}");
        assert_eq!(shield.main, Material::Pine);
        assert_eq!(shield.paint.pattern, Pattern::Bare);
        assert!(!shield.generic_only);
    }
}

/// Every family but bucklers, none of which the grids make of wood alone.
#[test]
fn every_family_but_bucklers_has_a_wooden_design() {
    let mut rng = Seed::new(3).rng();
    let mut families: Vec<Family> = (0..500)
        .map(|_| roll_wooden(&mut rng, Size::Medium, Material::Oak).unwrap())
        .map(|shield| shield.family())
        .collect();
    families.sort();
    families.dedup();
    assert_eq!(families, [Family::Round, Family::Kite, Family::Tower]);
}

#[test]
fn only_designs_that_can_be_wood_are_made() {
    let wooden: Vec<Design> = wooden_designs().collect();
    // Carved horn, rattan, hide, wicker and metal ones never.
    for design in [
        Design::Madu,
        Design::RattanShield,
        Design::Adarga,
        Design::Pelta,
        Design::Targhetta,
        Design::Targe,
    ] {
        assert!(!wooden.contains(&design), "{design:?}");
    }
    for design in [Design::VikingShield, Design::KiteShield, Design::Pavise] {
        assert!(wooden.contains(&design), "{design:?}");
    }
}

#[test]
fn no_wooden_shield_of_what_is_not_wood() {
    let mut rng = Seed::new(1).rng();
    assert!(roll_wooden(&mut rng, Size::Medium, Material::Steel).is_none());
}
