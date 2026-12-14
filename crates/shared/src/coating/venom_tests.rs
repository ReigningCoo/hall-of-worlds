//! Natural venom: who carries it, when it gets in, and what it does there.

use super::*;
use crate::bonus::{Amount, Source, Stat as BonusStat};
use crate::combat::{DamageType, Natural};
use crate::creature::CreatureKind;
use crate::sheet::Attribute;
use crate::vitals::{Points, Vital};

#[test]
fn only_a_giant_ants_sting_carries_venom() {
    assert_eq!(
        CreatureKind::GiantAnt.venom(Natural::Sting),
        Some(Venom::Formic)
    );
    assert!(Natural::Sting.venom(CreatureKind::GiantAnt).is_some());
    assert_eq!(CreatureKind::GiantAnt.venom(Natural::Bite), None);
    assert_eq!(CreatureKind::Wolf.venom(Natural::Bite), None);
}

#[test]
fn spiders_bite_and_scorpions_sting_with_venom() {
    use CreatureKind::{Drider, GiantScorpion, GiantSpider, ScorpionMan};
    assert_eq!(GiantSpider.venom(Natural::Bite), Some(Venom::Spider));
    assert_eq!(Drider.venom(Natural::Bite), Some(Venom::Spider));
    assert_eq!(GiantScorpion.venom(Natural::Sting), Some(Venom::Scorpion));
    assert_eq!(ScorpionMan.venom(Natural::Sting), Some(Venom::Scorpion));
    // The scorpion's pincers only grip; a drider's fists are a person's.
    assert_eq!(GiantScorpion.venom(Natural::Claws), None);
    assert_eq!(Drider.venom(Natural::Fist), None);
    // Every kind that strikes with a venomous weapon can reach it.
    for kind in [GiantSpider, GiantScorpion, Drider, ScorpionMan] {
        assert!(
            kind.natural_weapons()
                .iter()
                .any(|natural| kind.venom(*natural).is_some()),
            "{kind:?}"
        );
    }
}

#[test]
fn venom_gets_in_only_by_a_sting_or_bite_that_harmed() {
    // A sting is all point, so it lets venom in whenever it harms.
    let damage = Natural::Sting.split().main();
    assert_eq!(damage, DamageType::Stab);
    assert!(enters(Some(damage), Points::whole(1)));
    assert!(!enters(Some(damage), Points::ZERO));
    assert!(!enters(Some(DamageType::Blunt), Points::whole(5)));
}

#[test]
fn venom_drains_and_weakens_as_a_coatings_wound() {
    let venom = Natural::Sting.venom(CreatureKind::GiantAnt).expect("venom");
    let effects = wound(&venom, 100);
    assert_eq!(effects.len(), 2);
    let drain = &effects[0];
    assert_eq!(drain.source, Source::Coated(Wound::Draining));
    // 2 steps × 5 points over 10 s: a point a second.
    assert_eq!(drain.bonuses[0].stat, BonusStat::Drain(Vital::Health));
    assert_eq!(drain.bonuses[0].amount, Amount::Flat(1000));
    let weak = &effects[1];
    assert_eq!(weak.source, Source::Coated(Wound::Weakening));
    let lowered: Vec<_> = weak.bonuses.iter().map(|bonus| bonus.stat).collect();
    assert!(lowered.contains(&BonusStat::Attribute(Attribute::Strength)));
    assert!(lowered.contains(&BonusStat::Attribute(Attribute::Agility)));
    assert!(weak.end > drain.end);
}

#[test]
fn a_giant_centipedes_bite_carries_venom_and_a_beetles_nothing() {
    use CreatureKind::{GiantBeetle, GiantCentipede};
    assert_eq!(GiantCentipede.venom(Natural::Bite), Some(Venom::Centipede));
    for natural in GiantBeetle.natural_weapons() {
        assert_eq!(GiantBeetle.venom(*natural), None, "{natural:?}");
    }
    assert!(!Venom::Centipede.doses().is_empty());
}
