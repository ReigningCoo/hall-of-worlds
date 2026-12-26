//! Knuckledusters (blunt weapons plan PR 3): held on the hand, punching by
//! the Unarmed skill and Defence, harder than a bare fist.

use super::*;
use crate::blunt::{BluntForm, Family, roll_blunt};
use crate::bonus::{Raised, gear_skills};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::skill::{SkillId, Skills};

fn knuckles(seed: u64) -> BluntForm {
    roll_blunt(&mut Seed::new(seed).rng(), Family::Fist, Quality::Common)
}

fn item(form: BluntForm) -> Item {
    let mut item = Item::new(Id::for_test(1), form.family.kind());
    item.quality = Some(Quality::Common);
    item.form = Some(ItemForm::Blunt(Box::new(form)));
    item
}

fn weapon(seed: u64) -> Weapon {
    Weapon::of(&item(knuckles(seed))).expect("knuckledusters are a weapon")
}

fn holding<'a>(
    kind: CreatureKind,
    attributes: &'a Attributes,
    skills: &'a Skills,
    wielded: Wielded,
) -> Fighter<'a> {
    Fighter {
        form: None,
        kind,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded,
        guard: Guard::NONE,
        worn: &[],
    }
}

#[test]
fn a_knuckleduster_is_held_but_fought_with_as_unarmed() {
    for seed in 0..100 {
        let weapon = weapon(seed);
        assert!(weapon.is_unarmed() && !weapon.is_bare());
        assert!(!weapon.is_edged());
        assert_eq!(weapon.skill, None);
        assert_eq!(
            weapon.attack_skill(CreatureKind::Human),
            SkillId::find("combat/melee/unarmed/human")
        );
        assert_eq!(
            weapon.defence_skill(),
            SkillId::find("combat/melee/defence/unarmed")
        );
        assert_eq!(weapon.reach(), Weapon::UNARMED.reach());
    }
    assert!(Weapon::UNARMED.is_unarmed() && Weapon::UNARMED.is_bare());
}

#[test]
fn a_knuckleduster_punch_practises_unarmed_and_is_never_swapped() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    // A kind with more natural weapons than a fist, so a swap would show.
    let kind = CreatureKind::ALL
        .into_iter()
        .find(|kind| kind.natural_weapons().len() > 1)
        .expect("some kind bites or claws too");
    let knuckles = weapon(1);
    let wielded = Wielded {
        main: knuckles,
        off: None,
        shield: None,
        slung: None,
    };
    let fighter = holding(kind, &attributes, &skills, wielded);
    for n in 0..8 {
        let swing = fighter.swing(n);
        assert_eq!(swing.weapon, knuckles);
        assert_eq!(
            fighter.practised_by(&swing),
            vec![knuckles.attack_skill(kind).unwrap()]
        );
    }
    let unarmed = SkillId::find("combat/melee/unarmed").unwrap();
    assert_eq!(knuckles.attack_skill(kind).unwrap().parent(), Some(unarmed));
}

#[test]
fn a_knuckleduster_harms_more_than_a_bare_fist() {
    for seed in 0..100 {
        let weapon = weapon(seed);
        for strength in [50, 100, 200] {
            let bare = blow(&Weapon::UNARMED, strength, 1000);
            assert!(blow(&weapon, strength, 1000) > bare, "{seed} {strength}");
        }
        let ideal = ideal_damage(&weapon, 100);
        assert!(ideal.average > ideal_damage(&Weapon::UNARMED, 100).average);
    }
}

#[test]
fn spiked_knuckledusters_stab_and_plain_ones_strike_blunt() {
    let mut spiked = false;
    for seed in 0..200 {
        let form = knuckles(seed);
        let split = weapon(seed).split;
        assert_eq!(split.of_type(DamageType::Cut), 0);
        if form.spikes {
            spiked = true;
            assert!(split.of_type(DamageType::Stab) > 0, "{}", form.name());
        } else {
            assert_eq!(split, Split::of_blunt(&form));
        }
    }
    assert!(spiked);
}

#[test]
fn two_knuckledusters_are_dual_wielded() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    let wielded = Wielded {
        main: weapon(1),
        off: Some(weapon(2)),
        shield: None,
        slung: None,
    };
    let fighter = holding(CreatureKind::Human, &attributes, &skills, wielded);
    let (first, second) = (fighter.swing(0), fighter.swing(1));
    assert!(!first.off_hand && second.off_hand);
    let practised = fighter.practised_by(&second);
    assert!(practised.contains(&SkillId::find("combat/melee/dual").unwrap()));
    assert!(practised.contains(&SkillId::find("combat/melee/unarmed/human").unwrap()));
}

#[test]
fn a_knuckledusters_quality_raises_unarmed_for_every_kind() {
    let skills = gear_skills(&item(knuckles(1)));
    assert!(skills.contains(&SkillId::find("combat/melee/unarmed").unwrap()));
    assert!(skills.contains(&SkillId::find("combat/melee/defence/unarmed").unwrap()));
    assert!(!skills.contains(&SkillId::find("combat/melee/unarmed/human").unwrap()));
}

#[test]
fn knuckledusters_held_in_both_hands_are_wielded() {
    use crate::item::{Inventory, StackLimits};
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (40, 40),
        ..Inventory::default()
    };
    for n in [1, 2] {
        let mut knuckles = item(knuckles(n as u64));
        knuckles.id = Id::for_test(n);
        inventory
            .give(knuckles, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
        inventory.wear(Id::for_test(n)).expect("held");
    }
    let wielded = Wielded::of(&inventory);
    assert!(wielded.is_dual());
    assert!(wielded.main.is_unarmed() && !wielded.main.is_bare());
}
