//! Blunt weapons in combat (blunt weapons plan PR 2).

use super::*;
use crate::blunt::{BluntForm, Build, Family, MOST_RIGID_CUT, roll_blunt};
use crate::creature::{CreatureKind, Size};
use crate::id::Id;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::rng::Seed;

const ROLLS: u64 = 500;

fn rolled(family: Family) -> impl Iterator<Item = BluntForm> {
    (0..ROLLS).map(move |seed| roll_blunt(&mut Seed::new(seed).rng(), family, Quality::Common))
}

fn item(form: BluntForm) -> Item {
    let mut item = Item::new(Id::for_test(1), form.family.kind());
    item.form = Some(ItemForm::Blunt(Box::new(form)));
    item
}

#[test]
fn rigid_heads_cut_a_tenth_at_most_and_whips_may_cut_more() {
    let mut whip_cuts = false;
    for family in Family::ALL {
        for form in rolled(family) {
            let split = Split::of_blunt(&form);
            assert!(split.blunt > 0, "{}", form.name());
            if form.build == Build::Lash {
                whip_cuts |= split.cut > MOST_RIGID_CUT;
            } else {
                assert!(split.cut <= MOST_RIGID_CUT, "{}", form.name());
            }
        }
    }
    assert!(whip_cuts);
}

#[test]
fn a_blunt_weapon_practises_its_own_skill() {
    // Knuckledusters punch by Unarmed instead: `knuckle_tests.rs`.
    for family in Family::ALL.into_iter().filter(|&f| f != Family::Fist) {
        for form in rolled(family).take(50) {
            let weapon = Weapon::of(&item(form)).expect("a blunt weapon");
            assert_eq!(weapon.family, Some(WeaponType::Blunt(family)));
            let own = weapon.skill.expect("a leaf for every name");
            assert_eq!(weapon.attack_skill(CreatureKind::Human), Some(own));
            assert!(own.path().starts_with("combat/melee/"), "{}", own.path());
            assert!(weapon.defence_skill().is_some(), "{family:?}");
            assert!(!weapon.is_edged());
        }
    }
}

#[test]
fn whips_reach_their_lash_but_no_more_than_three_metres() {
    let reach = |family| {
        rolled(family)
            .map(|form| Weapon::of(&item(form)).unwrap().length_mm)
            .max()
            .unwrap()
    };
    let whip = reach(Family::Whip);
    assert!(whip <= LASH_MOST_MM);
    assert!(whip > reach(Family::Club));
    let longest = reach_between(
        Size::Medium,
        u64::from(LASH_MOST_MM / MM_PER_UNIT),
        Size::Medium,
    );
    let most = Weapon {
        length_mm: whip,
        ..Weapon::UNARMED
    };
    assert!(reach_between(Size::Medium, most.reach(), Size::Medium) <= longest);
}

#[test]
fn spiked_and_lashing_blunt_weapons_take_a_coating_and_plain_staves_do_not() {
    use crate::coating::coatable;
    let stabs = |form: &BluntForm| Split::of_blunt(form).blunt < 1000;
    let spiked = rolled(Family::Mace).find(stabs).expect("some maces stab");
    assert!(coatable(&item(spiked)));
    let plain = rolled(Family::Staff).find(|form| !stabs(form));
    assert!(!coatable(&item(plain.expect("some staves only strike"))));
}

#[test]
fn a_two_handed_blunt_weapon_takes_both_hands() {
    use crate::wear::takes_one_place;
    let two = rolled(Family::Staff).find(BluntForm::two_handed).unwrap();
    assert!(!takes_one_place(&item(two)));
    let one = rolled(Family::Club)
        .find(|form| !form.two_handed())
        .unwrap();
    assert!(takes_one_place(&item(one)));
}

/// A blunt weapon named `name`, rolled in `family`, for combat.
fn weapon_named(family: Family, name: &str) -> Weapon {
    let form = rolled(family).find(|form| form.name() == name).unwrap();
    Weapon::of(&item(form)).unwrap()
}

#[test]
fn a_cosh_is_heard_less_far_than_a_mace_and_a_whip_further() {
    use crate::dungeon::{Cell, Level};
    use crate::noise::{Hearer, Loudness, Noise, chance};
    use crate::spot::Spot;

    let mut level = Level::new(0, 0, 40, 3);
    for x in 0..40 {
        for y in 0..3 {
            level.set(x, y, Cell::Floor);
        }
    }
    let at = |x: i64| Spot::middle_of((x, 1));
    let hears = |weapon: &Weapon, x: i64| {
        let hearer = Hearer {
            at: at(x),
            hearing: crate::creature::Acuity::Normal,
            seed: Seed::new(7),
        };
        chance(&level, &Noise::blow(at(0), weapon.loudness), &hearer) > 0
    };
    let cosh = weapon_named(Family::Club, "Cosh");
    let mace = weapon_named(Family::Mace, "Mace");
    let whip = weapon_named(Family::Whip, "Bullwhip");
    let slungshot = weapon_named(Family::Chain, "Slungshot");
    assert_eq!(cosh.loudness, Loudness::Silent);
    assert_eq!(slungshot.loudness, Loudness::Silent);
    assert_eq!(mace.loudness, Loudness::Ordinary);
    assert_eq!(whip.loudness, Loudness::Loud);
    // A blade, bare hands: a fight's usual.
    assert_eq!(Weapon::UNARMED.loudness, Loudness::Ordinary);

    // Beside it, all are heard; a few cells off, the cosh no longer.
    assert!(hears(&cosh, 0) || hears(&cosh, 1));
    assert!(!hears(&cosh, 3) && hears(&mace, 3));
    // Past a mace's reach, the whip's crack still carries.
    assert!(!hears(&mace, 10) && hears(&whip, 10));
    assert!(!hears(&whip, 17));
}
