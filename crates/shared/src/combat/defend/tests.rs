//! The Defend ability (shields plan PR 5).

use super::*;
use crate::bonus::{Effects, Raised};
use crate::combat::{Fighter, Guard, Weapon, Wielded};
use crate::creature::Size;
use crate::energy::paced_move;
use crate::hit_location::Sector;
use crate::id::Id;
use crate::item::Quality;
use crate::sheet::Attributes;
use crate::shield::Family;
use crate::skill::Skills;

fn shield(family: Family, face_cm2: u32) -> HeldShield {
    HeldShield {
        id: Id::for_test(1),
        family,
        grams: 4000,
        quality: Quality::Common,
        size: Size::Medium,
        face_cm2,
        bash: crate::combat::Split::BLUNT,
        hardness: 100,
        working: 1000,
    }
}

fn guard_at(now: u64, held: Option<&HeldShield>) -> Guard {
    let effects = Effects(defend(0, held, CreatureKind::Human).to_vec());
    Guard::of(&crate::bonus::Totals::of(effects.bonuses(now)))
}

#[test]
fn a_buckler_costs_nothing_to_move_with_and_the_largest_kite_a_third() {
    let human = CreatureKind::Human;
    assert_eq!(move_slowing(None, human), 0);
    // A 35 cm buckler.
    let buckler = shield(Family::Buckler, 960);
    assert_eq!(move_slowing(Some(&buckler), human), 0);
    // A round shield of 90 cm: about a quarter.
    let round = shield(Family::Round, 6360);
    let slowed = move_slowing(Some(&round), human);
    assert!(
        (15 * PER_CENT as u32..30 * PER_CENT as u32).contains(&slowed),
        "{slowed}"
    );
    // As large as any: a third.
    let largest = shield(Family::Kite, 20_000);
    let most = move_slowing(Some(&largest), human);
    assert_eq!(most, MOST_MOVE_PERCENT * PER_CENT as u32);
    // A scorpion man's covers its upper body, so it slows it too.
    assert!(move_slowing(Some(&largest), CreatureKind::ScorpionMan) > 0);
}

#[test]
fn the_guard_is_raised_two_seconds_and_recharges_six() {
    let [guard, recharge] = defend(100, None, CreatureKind::Human);
    assert_eq!(guard.end, Some(100 + 40));
    assert_eq!(recharge.end, Some(100 + 120));
    let effects = [guard, recharge];
    assert!(recharging(&effects, 100));
    assert!(recharging(&effects, 219));
    assert!(!recharging(&effects, 220));
    assert_eq!(recharge_span(&effects, 150), Some((100, 220)));
    assert_eq!(recharge_span(&effects, 220), None);
}

#[test]
fn without_a_shield_only_attacks_are_slowed() {
    let [_, recharge] = defend(0, None, CreatureKind::Human);
    assert!(recharge.bonuses.iter().all(|b| b.stat != Stat::MoveCost));
    let held = shield(Family::Kite, 6000);
    let [_, recharge] = defend(0, Some(&held), CreatureKind::Human);
    assert!(recharge.bonuses.iter().any(|b| b.stat == Stat::MoveCost));
}

#[test]
fn defence_is_raised_then_attacks_wind_up_slower_while_it_recharges() {
    let attributes = Attributes::default();
    let skills = Skills::default();
    let fighter = |guard: Guard| Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes: &attributes,
        skills: Some(&skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield: None,
            slung: None,
        },
        guard,
        worn: &[],
    };
    let plain = fighter(Guard::NONE);
    let raised = fighter(guard_at(10, None));
    let by = Weapon::UNARMED;
    let before = plain.defence_power(Sector::Front, &by);
    assert_eq!(raised.defence_power(Sector::Front, &by), before * 3 / 2);
    // After the guard, still recharging: Defence as before, wind-ups longer.
    let after = fighter(guard_at(60, None));
    assert_eq!(after.defence_power(Sector::Front, &by), before);
    let (swing, slow) = (plain.swing(0), after.swing(0));
    assert_eq!(slow.wind_up, swing.wind_up * 3 / 2);
    assert_eq!(slow.cost, swing.cost + swing.wind_up / 2);
    let (kick, slow_kick) = (plain.kick(), after.kick());
    assert!(slow_kick.wind_up > kick.wind_up);
    // Recharged: as before.
    assert_eq!(fighter(guard_at(120, None)).swing(0), swing);
}

#[test]
fn moves_cost_more_while_it_recharges_with_a_shield() {
    let mut sheet = Sheet::default();
    assert_eq!(sheet.move_cost_per_mille(&[], 0), 1000);
    let held = shield(Family::Kite, 20_000);
    sheet.effects = Effects(defend(0, Some(&held), CreatureKind::Human).to_vec());
    assert_eq!(sheet.move_cost_per_mille(&[], 10), 1330);
    assert_eq!(sheet.move_cost_per_mille(&[], 120), 1000);
    assert_eq!(paced_move(300, 1330), 399);
}
