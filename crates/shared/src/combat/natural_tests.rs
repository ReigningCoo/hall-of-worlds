use super::*;
use crate::body::{Feet, Layout};
use crate::creature::CreatureKind;
use crate::hit_location::Striker;
use crate::rng::Seed;
use crate::sheet::Attributes;

fn bare(kind: CreatureKind, attributes: &Attributes) -> Fighter<'_> {
    Fighter::mob(
        kind,
        attributes,
        Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield: None,
            slung: None,
        },
        &[],
        Guard::NONE,
    )
}

#[test]
fn claws_cut_bites_and_horns_stab_hooves_and_fists_strike_blunt() {
    let most = |natural: Natural| {
        let split = natural.split();
        DamageType::ALL
            .into_iter()
            .max_by_key(|kind| split.of_type(*kind))
            .unwrap()
    };
    assert_eq!(most(Natural::Claws), DamageType::Cut);
    assert_eq!(most(Natural::Bite), DamageType::Stab);
    assert_eq!(most(Natural::Horns), DamageType::Stab);
    assert_eq!(most(Natural::Hooves), DamageType::Blunt);
    assert_eq!(most(Natural::Fist), DamageType::Blunt);
    assert_eq!(Natural::Sting.split().of_type(DamageType::Stab), 1000);
}

#[test]
fn every_kind_strikes_with_something_and_people_with_fists() {
    for kind in CreatureKind::ALL {
        assert!(!kind.natural_weapons().is_empty(), "{kind:?}");
    }
    for kind in [CreatureKind::Human, CreatureKind::Elf, CreatureKind::Dwarf] {
        assert_eq!(kind.natural_weapons(), &[Natural::Fist]);
        assert_eq!(kind.kick_with(), Natural::Foot);
    }
    assert_eq!(CreatureKind::Horse.kick_with(), Natural::Hooves);
}

#[test]
fn everything_hoofed_kicks_with_its_hooves() {
    for kind in CreatureKind::ALL {
        let hoofed = Layout::of(kind).is_some_and(|body| body.parts.feet == Feet::Hooves);
        let kicks = kind.kick_with() == Natural::Hooves;
        assert_eq!(kicks, hoofed, "{kind:?}");
        if kind.natural_weapons().contains(&Natural::Hooves) {
            assert!(kicks, "{kind:?}");
        }
    }
}

#[test]
fn bare_handed_swings_take_turns_with_the_kinds_weapons() {
    let attributes = Attributes::all(100);
    let horse = bare(CreatureKind::Horse, &attributes);
    assert_eq!(horse.swing(0).weapon.natural, Some(Natural::Bite));
    assert_eq!(horse.swing(1).weapon.natural, Some(Natural::Hooves));
    assert_eq!(horse.swing(2).weapon.natural, Some(Natural::Bite));
    let wolf = bare(CreatureKind::Wolf, &attributes);
    let bite = wolf.swing(0);
    assert_eq!(bite.weapon.split, Natural::Bite.split());
    // As quick as a punch, and the unarmed skill's.
    let human = bare(CreatureKind::Human, &attributes);
    assert_eq!(bite.cost, human.swing(0).cost);
    assert!(bite.weapon.attack_skill(CreatureKind::Wolf).is_some());
    assert_eq!(horse.kick().weapon.natural, Some(Natural::Hooves));
}

#[test]
fn a_bite_strikes_harder_than_a_fist_and_a_beak_softer() {
    assert_eq!(blow(&Weapon::UNARMED, 100, 1000), 1000);
    assert_eq!(blow(&Weapon::natural(Natural::Fist), 100, 1000), 1000);
    assert_eq!(blow(&Weapon::natural(Natural::Bite), 100, 1000), 1300);
    assert!(blow(&Weapon::natural(Natural::Beak), 100, 1000) < 1000);
    // A weapon in hand is used instead.
    assert_eq!(Weapon::UNARMED.natural_harm(), 1000);
}

#[test]
fn a_kick_starts_at_the_hip_and_reaches_the_ground() {
    let arm = Striker::of_kind(CreatureKind::Human).unwrap();
    let kick = Striker::kick(CreatureKind::Human).unwrap();
    assert!(kick.shoulder < arm.shoulder);
    assert!(kick.shoulder - kick.arm <= 0, "{kick:?}");
    assert!(Striker::kick(CreatureKind::Horse).is_some());
    assert!(Striker::kick(CreatureKind::Chicken).is_some());
}

#[test]
fn hooves_kick_harder_than_feet() {
    let attributes = Attributes::all(100);
    let horse = bare(CreatureKind::Horse, &attributes);
    let human = bare(CreatureKind::Human, &attributes);
    let target = bare(CreatureKind::Human, &attributes);
    let (mut hooves, mut feet) = (0, 0);
    for seed in 0..200 {
        let luck = || Seed::new(seed).rng();
        hooves += horse.kick_force(&mut luck()).0;
        feet += human.kick_force(&mut luck()).0;
        let _ = horse.kick_harm(&target, true, None, &mut luck());
    }
    assert!(hooves > feet);
}
