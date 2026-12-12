//! Bleeding (combat feedback plan PR 5).

use super::*;
use crate::bonus::Source;
use crate::hit_location::PartKind;
use crate::vitals::Points;

const SECOND: u64 = 20;

fn struck(damage: DamageType) -> Option<Struck> {
    Some(Struck {
        part: PartKind::Chest,
        side: None,
        damage,
    })
}

#[test]
fn only_sharp_critical_hits_at_the_gate_bleed() {
    let cut = struck(DamageType::Cut);
    let harm = Points::whole(4);
    assert!(Bleed::of(true, cut, harm, 25, 0).is_some());
    assert!(Bleed::of(true, struck(DamageType::Stab), harm, 60, 0).is_some());
    // Not a critical, blunt, nothing struck, or too little skill.
    assert_eq!(Bleed::of(false, cut, harm, 100, 0), None);
    assert_eq!(
        Bleed::of(true, struck(DamageType::Blunt), harm, 100, 0),
        None
    );
    assert_eq!(Bleed::of(true, None, harm, 100, 0), None);
    assert_eq!(Bleed::of(true, cut, harm, 24, 0), None);
}

#[test]
fn it_lasts_five_seconds_a_point() {
    let bleed = Bleed::of(true, struck(DamageType::Cut), Points::whole(4), 25, 100).unwrap();
    assert_eq!(bleed.until, 100 + 20 * SECOND);
    assert_eq!(bleed.next, 100 + SECOND);
    // Too slight to bleed a whole second.
    let slight = Points(150);
    assert_eq!(
        Bleed::of(true, struck(DamageType::Cut), slight, 100, 0),
        None
    );
}

#[test]
fn skill_raises_the_rate() {
    assert_eq!(bleed_rate(24), None);
    assert_eq!(bleed_rate(BLEED_LEAST_PERCENT), Some(Points(LEAST_RATE)));
    assert_eq!(bleed_rate(100), Some(Points(MOST_RATE)));
    assert_eq!(bleed_rate(250), Some(Points(MOST_RATE)));
    let middle = bleed_rate(62).unwrap().milli();
    assert!(LEAST_RATE < middle && middle < MOST_RATE);
}

#[test]
fn at_the_gate_it_bleeds_about_the_hit_again() {
    let harm = Points::whole(6);
    let mut bleed = Bleed::of(true, struck(DamageType::Cut), harm, 25, 0).unwrap();
    let mut bled = 0;
    let mut ticks = 0;
    for tick in 0..=bleed.until + 5 * SECOND {
        if let Some(harm) = bleed.due(tick) {
            bled += harm.milli();
            ticks += 1;
        }
    }
    assert_eq!(ticks, 30);
    assert_eq!(bled, harm.milli());
    assert!(bleed.stopped(bleed.until + 1));
}

#[test]
fn harm_comes_once_a_second() {
    let mut bleed = Bleed::of(true, struck(DamageType::Stab), Points::whole(2), 100, 0).unwrap();
    assert_eq!(bleed.due(SECOND - 1), None);
    assert_eq!(bleed.due(SECOND), Some(Points(MOST_RATE)));
    assert_eq!(bleed.due(SECOND + 1), None);
    assert_eq!(bleed.due(2 * SECOND), Some(Points(MOST_RATE)));
}

#[test]
fn a_new_wound_joins_the_worse_and_longer() {
    let old = Bleed::of(true, struck(DamageType::Cut), Points::whole(10), 25, 0).unwrap();
    let new = Bleed::of(true, struck(DamageType::Cut), Points::whole(2), 100, 40).unwrap();
    let joined = old.joined(new);
    assert_eq!(joined.per_second, Points(MOST_RATE));
    assert_eq!(joined.until, old.until);
    assert_eq!(joined.next, old.next);
}

#[test]
fn it_shows_as_an_effect_with_no_bonuses() {
    let bleed = Bleed::of(true, struck(DamageType::Cut), Points::whole(2), 50, 7).unwrap();
    let effect = bleed.effect(7);
    assert_eq!(effect.source, Source::Bleeding);
    assert!(effect.bonuses.is_empty());
    assert_eq!(effect.end, Some(bleed.until));
}
