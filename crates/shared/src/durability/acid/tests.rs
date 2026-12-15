use super::*;
use crate::combat::DamageType;
use crate::durability::{SOFT, WearRule, Wears, armour_wear, blow_wear};

fn steel() -> WearRule {
    WearRule {
        wears: Wears::Weapon,
        hardness: 100,
        toughness: 100,
    }
}

fn fist() -> Striking {
    Striking {
        hardness: SOFT,
        bite: 1000,
        damage: DamageType::Blunt,
    }
}

#[test]
fn only_oozes_and_slimes_are_acid_and_oozes_are_stronger() {
    for kind in CreatureKind::ALL {
        let acid = matches!(kind, CreatureKind::Ooze | CreatureKind::Slime);
        assert_eq!(kind.acid().is_some(), acid, "{kind:?}");
    }
    let (ooze, slime) = (OOZE_ACID, SLIME_ACID);
    assert!(ooze.strength > slime.strength && ooze.bite > slime.bite);
}

#[test]
fn an_acid_touch_wears_armour_far_more_than_a_soft_blow() {
    let soft = fist();
    let acid = fist().of_kind(CreatureKind::Slime);
    assert_eq!(fist().of_kind(CreatureKind::Wolf), soft);
    let wear = |by: Striking| armour_wear(steel(), 10_000, by.hardness, by.bite);
    assert!(wear(acid) >= 10 * wear(soft).max(1));
    assert!(wear(fist().of_kind(CreatureKind::Ooze)) > wear(acid));
}

#[test]
fn a_weapon_striking_acid_wears_more_than_on_flesh_or_plate() {
    let flesh = Met::FLESH;
    assert_eq!(touching(CreatureKind::Human, flesh).hardest, SOFT);
    let ooze = touching(CreatureKind::Ooze, flesh);
    assert!(blow_wear(steel(), ooze.hardest) > blow_wear(steel(), 100));
    assert!(blow_wear(steel(), ooze.hardest) > 10 * blow_wear(steel(), flesh.hardest));
}
