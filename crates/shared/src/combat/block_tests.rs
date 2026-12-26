//! Blocking by facing (shields plan PR 3).

use super::*;
use crate::blunt;
use crate::body::Side;
use crate::bonus::Raised;
use crate::creature::{CreatureKind, Size};
use crate::hit_location::Sector;
use crate::id::Id;
use crate::item::Quality;
use crate::sheet::Attributes;
use crate::shield::Family;
use crate::skill::{SkillId, Skills};

fn shield(family: Family) -> HeldShield {
    HeldShield {
        id: Id::for_test(1),
        family,
        grams: 4000,
        quality: Quality::Common,
        size: Size::Medium,
        face_cm2: 4500,
        bash: crate::combat::Split::BLUNT,
        hardness: 100,
        working: 1000,
    }
}

/// A human with the shield's leaf at 60% and unarmed Defence at 10%.
fn skilled(family: Family) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(family.skill().unwrap(), 60);
    let unarmed = SkillId::find("combat/melee/defence/unarmed").unwrap();
    skills.set_percent(unarmed, 10);
    skills
}

fn fighter<'a>(
    attributes: &'a Attributes,
    skills: &'a Skills,
    shield: Option<HeldShield>,
) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield,
            slung: None,
        },
        guard: Guard::NONE,
        worn: &[],
    }
}

fn flail() -> Weapon {
    Weapon {
        family: Some(WeaponType::Blunt(blunt::Family::Flail)),
        grams: 1500,
        length_mm: 900,
        ..Weapon::UNARMED
    }
}

#[test]
fn a_shield_blocks_in_front_and_on_its_side_half_on_the_other_none_behind() {
    let attributes = Attributes::all(100);
    let skills = skilled(Family::Kite);
    let bare = fighter(&attributes, &skills, None);
    let held = fighter(&attributes, &skills, Some(shield(Family::Kite)));
    let by = &Weapon::UNARMED;
    let weapon = bare.block(Sector::Front, by).power;
    let front = held.block(Sector::Front, by);
    assert!(front.shield.is_some());
    assert!(front.power > weapon);
    let left = held.block(Sector::Flank(Side::Left), by);
    assert_eq!(left, front);
    let right = held.block(Sector::Flank(Side::Right), by);
    assert_eq!(right.power, (front.power / 2).max(weapon));
    let rear = held.block(Sector::Rear, by);
    assert_eq!(
        rear,
        Block {
            power: weapon,
            shield: None,
            held: None,
        }
    );
    // Without a shield, the same from everywhere.
    for sector in [Sector::Front, Sector::Rear, Sector::Flank(Side::Right)] {
        assert_eq!(bare.block(sector, by).power, weapon);
    }
}

#[test]
fn a_buckler_counts_the_same_on_both_sides() {
    let attributes = Attributes::all(100);
    let skills = skilled(Family::Buckler);
    let held = fighter(&attributes, &skills, Some(shield(Family::Buckler)));
    let by = &Weapon::UNARMED;
    let left = held.block(Sector::Flank(Side::Left), by);
    assert_eq!(held.block(Sector::Flank(Side::Right), by), left);
    assert!(held.block(Sector::Rear, by).shield.is_none());
}

#[test]
fn the_better_of_weapon_and_shield_counts() {
    let attributes = Attributes::all(100);
    let mut skills = skilled(Family::Round);
    let unarmed = SkillId::find("combat/melee/defence/unarmed").unwrap();
    skills.set_percent(unarmed, 100);
    skills.set_percent(Family::Round.skill().unwrap(), 0);
    let held = fighter(&attributes, &skills, Some(shield(Family::Round)));
    let bare = fighter(&attributes, &skills, None);
    let block = held.block(Sector::Front, &Weapon::UNARMED);
    assert!(block.shield.is_none());
    assert_eq!(
        block.power,
        bare.block(Sector::Front, &Weapon::UNARMED).power
    );
}

#[test]
fn flails_get_round_a_quarter_of_the_shield() {
    let attributes = Attributes::all(100);
    let skills = skilled(Family::Kite);
    let held = fighter(&attributes, &skills, Some(shield(Family::Kite)));
    let full = held.block(Sector::Front, &Weapon::UNARMED).power;
    let rounded = held.block(Sector::Front, &flail()).power;
    assert_eq!(rounded, full * ROUNDED_SHARE / 1000);
    assert!(flail().rounds_shields());
    assert!(!Weapon::UNARMED.rounds_shields());
}

#[test]
fn flails_recover_slower() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    let mut with = fighter(&attributes, &skills, None);
    with.wielded.main = flail();
    let swing = with.swing(0);
    let plain = attack_cost(&flail(), attributes.agility, 0, None);
    assert_eq!(swing.wind_up, wind_up(plain));
    assert!(swing.cost > plain);
    assert_eq!(
        swing.cost,
        wind_up(plain) + (plain - wind_up(plain)) * FLAIL_RECOVERY / 1000
    );
}

#[test]
fn blocks_by_the_shield_practise_its_leaf() {
    let attributes = Attributes::all(100);
    let skills = skilled(Family::Tower);
    let held = fighter(&attributes, &skills, Some(shield(Family::Tower)));
    assert_eq!(
        held.practised_defending(Some(Family::Tower)),
        Family::Tower.skill()
    );
    assert_eq!(
        held.practised_defending(None),
        SkillId::find("combat/melee/defence/unarmed")
    );
}

#[test]
fn a_blow_from_behind_meets_no_shield() {
    let attributes = Attributes::all(100);
    let skills = skilled(Family::Kite);
    let attacker = fighter(&attributes, &skills, None);
    let defender = fighter(&attributes, &skills, Some(shield(Family::Kite)));
    let body = |x: i64| Body {
        at: crate::spot::Spot::new(x, 0),
        height: 0,
        size: Size::Medium,
        high: false,
        swims: false,
    };
    // The defender faces east (heading 0); the attacker stands east, then west.
    let placed = |x| Placed {
        attacker: body(x),
        target: body(0),
        heading: crate::facing::Heading::EAST,
    };
    let swing = attacker.swing(0);
    let mut rng = crate::rng::Seed::new(1).rng();
    let front = attacker.harm(&swing, &defender, Some(&placed(240)), &mut rng);
    assert!(front.shield.is_some());
    let behind = attacker.harm(&swing, &defender, Some(&placed(-240)), &mut rng);
    assert!(behind.shield.is_none());
}
