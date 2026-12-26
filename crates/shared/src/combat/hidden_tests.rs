//! Hidden parts (blunt weapons plan PR 9).

use super::*;
use crate::blunt::{Family, Hidden, commission_blunt};
use crate::bonus::Raised;
use crate::creature::{CreatureKind, Layer, Size};
use crate::id::Id;
use crate::item::{Item, Quality};
use crate::item_form::{ItemForm, Limits};
use crate::protection::{Guard as Armour, Reduction, expected_through};
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::skill::Skills;
use crate::vitals::CALM_AFTER;

fn commissioned(name: &str) -> Item {
    commissioned_by(name, 7)
}

fn commissioned_by(name: &str, seed: u64) -> Item {
    let mut rng = Seed::new(seed).rng();
    let rolled = commission_blunt(&mut rng, name, Quality::Common, Size::Medium, &Limits::NONE)
        .expect("a row by that name");
    let mut item = Item::new(Id::for_test(1), rolled.form.family.kind());
    item.form = Some(ItemForm::Blunt(Box::new(rolled.form)));
    item
}

/// A staff with a spike hidden in it, striking only blunt in sight.
fn makila() -> Weapon {
    Weapon {
        family: Some(WeaponType::Blunt(Family::Staff)),
        split: Split::new(0, 0, 1000),
        hidden: Some(DamageType::Stab),
        grams: 600,
        length_mm: 1200,
        ..Weapon::UNARMED
    }
}

/// Padding: worst against blunt, so a point gets more through it.
fn padding() -> Armour {
    Armour {
        layer: Layer::Outer,
        reduction: Reduction::new(300, 200, 600),
        cover: 1000,
        item: None,
        hardness: 100,
    }
}

#[test]
fn hidden_parts_are_never_in_the_split() {
    for (name, kind) in [("Makila", DamageType::Stab), ("Jitte", DamageType::Cut)] {
        let mut hidden = 0;
        for seed in 0..100 {
            let weapon = Weapon::of(&commissioned_by(name, seed)).expect("a weapon");
            // Spikes in sight already stab: then the hidden one adds nothing.
            match weapon.split.of_type(kind) {
                0 => assert_eq!(weapon.hidden, Some(kind), "{name}"),
                _ => assert_eq!(weapon.hidden, None, "{name}"),
            }
            hidden += usize::from(weapon.hidden.is_some());
        }
        assert!(hidden > 50, "{name}: {hidden}");
    }
    let staff = Weapon::of(&commissioned("Quarterstaff")).expect("a weapon");
    assert_eq!(staff.hidden, None);
}

#[test]
fn others_never_learn_of_a_hidden_part() {
    let item = commissioned("Makila");
    let seen = item.form.as_ref().map(ItemForm::as_seen);
    let Some(ItemForm::Blunt(form)) = seen else {
        panic!("still a blunt weapon");
    };
    assert_eq!(form.hidden, Hidden::None);
}

#[test]
fn a_hidden_part_needs_skill_the_weakest_place_and_to_get_more_through() {
    let guards = [padding()];
    let blunt = expected_through(&guards, DamageType::Blunt, 1000);
    assert!(expected_through(&guards, DamageType::Stab, 1000) > blunt);
    let strike = |skill, weakest, guards: &[Armour], visible| {
        hidden_strike(&makila(), skill, weakest, guards, visible)
    };
    assert_eq!(strike(25, true, &guards, blunt), Some(DamageType::Stab));
    assert_eq!(strike(100, true, &guards, blunt), Some(DamageType::Stab));
    // Below the least skill, or anywhere but the weakest place: never.
    assert_eq!(strike(HIDDEN_LEAST_PERCENT - 1, true, &guards, blunt), None);
    assert_eq!(strike(100, false, &guards, blunt), None);
    // Bare, the point gets no more through than the blow in sight.
    assert_eq!(strike(100, true, &[], 1000), None);
    // No hidden part, nothing.
    let plain = Weapon {
        hidden: None,
        ..makila()
    };
    assert_eq!(hidden_strike(&plain, 100, true, &guards, blunt), None);
}

fn fighter<'a>(attributes: &'a Attributes, skills: &'a Skills, main: Weapon) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main,
            off: None,
            shield: None,
            slung: None,
        },
        guard: Guard::NONE,
        worn: &[],
    }
}

#[test]
fn bare_or_unskilled_never_meets_the_hidden_part() {
    let attributes = Attributes::all(100);
    let mut master = Skills::default();
    master.set_all(100);
    let novice = Skills::default();
    let target = fighter(&attributes, &novice, Weapon::UNARMED);
    for skills in [&master, &novice] {
        let attacker = fighter(&attributes, skills, makila());
        let swing = attacker.swing(0);
        for seed in 0..300 {
            let hit = attacker.harm(&swing, &target, None, &mut Seed::new(seed).rng());
            assert!(!hit.hidden);
            assert_eq!(hit.struck.map(|s| s.damage), Some(DamageType::Blunt));
        }
    }
}

#[test]
fn the_first_hidden_blow_in_a_fight_is_a_critical() {
    let (one, two) = (Id::for_test(1), Id::for_test(2));
    let mut revealed = Revealed::default();
    assert!(!revealed.struck(one, false, 0), "a blow in sight");
    assert!(revealed.struck(one, true, 10), "first use");
    assert_eq!(Critical::of_hidden(true), Some(Critical::Hidden));
    assert!(!revealed.struck(one, true, 20), "known now");
    assert!(revealed.struck(two, true, 20), "someone else's is new");
    // Ordinary blows keep the fight going past when it would have ended.
    let later = 20 + CALM_AFTER;
    assert!(!revealed.struck(one, false, later));
    assert!(!revealed.struck(one, true, later + 1));
    // A fight that has ended forgets it.
    assert!(revealed.struck(one, true, later + 2 + CALM_AFTER));
    assert_eq!(Critical::of_hidden(false), None);
    assert_eq!(
        critical_harm(crate::vitals::Points(100), Some(Critical::Hidden)),
        crate::vitals::Points(200)
    );
}

#[test]
fn only_so_many_attackers_are_remembered() {
    let mut revealed = Revealed::default();
    for n in 1..=REVEALED_KEPT as u64 + 1 {
        assert!(revealed.struck(Id::for_test(n.into()), true, n));
    }
    // The first, whose fight ends soonest, made room for the last.
    let last = REVEALED_KEPT as u64 + 1;
    assert!(!revealed.struck(Id::for_test(last.into()), true, last));
    assert!(revealed.struck(Id::for_test(1), true, last));
}
