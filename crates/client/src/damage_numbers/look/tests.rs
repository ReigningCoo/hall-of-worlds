use shared::combat::HarmKind;
use shared::id::Id;
use shared::vitals::Points;

use super::super::place::Place;
use super::super::told::{Told, What, Whose};
use super::{LIFE, colour, fade, offset, scale, size, words};

fn number(what: What, critical: bool, own: bool) -> Told {
    Told {
        whose: Whose::Other(Id::for_test(1)),
        what,
        amount: Points(11_200),
        critical,
        own,
    }
}

#[test]
fn harm_is_taken_away_and_healing_added_in_whole_points_rounded_up() {
    assert_eq!(
        words(&number(What::Harm(HarmKind::Blow), false, true)),
        "-12"
    );
    assert_eq!(words(&number(What::Heal, false, true)), "+12");
}

#[test]
fn bleeding_shows_tenths() {
    let bleed = |milli| {
        words(&Told {
            amount: Points(milli),
            ..number(What::Harm(HarmKind::Bleed), false, true)
        })
    };
    assert_eq!(bleed(200), "-0.2");
    assert_eq!(bleed(250), "-0.3");
    assert_eq!(bleed(1000), "-1.0");
}

#[test]
fn each_kind_has_its_own_colour() {
    let kinds = [
        What::Harm(HarmKind::Blow),
        What::Harm(HarmKind::Magic),
        What::Harm(HarmKind::Poison),
        What::Harm(HarmKind::Bleed),
        What::Heal,
    ];
    for (i, a) in kinds.iter().enumerate() {
        for b in &kinds[i + 1..] {
            assert_ne!(colour(*a), colour(*b));
        }
    }
}

#[test]
fn criticals_are_larger_and_others_fights_smaller() {
    let blow = What::Harm(HarmKind::Blow);
    let plain = size(&number(blow, false, true));
    assert!(size(&number(blow, true, true)) > plain);
    assert!(size(&number(blow, false, false)) < plain);
}

#[test]
fn a_number_rises_slowing_then_fades_out() {
    let (right, left) = (Place::free(&[], 0), Place::free(&[], 1));
    assert_eq!(offset(0.0, right).y, 0.0);
    assert!(offset(0.0, right).x > 0.0 && offset(0.0, left).x < 0.0);
    let (early, late) = (offset(LIFE * 0.25, right), offset(LIFE, right));
    assert!(early.y < 0.0 && late.y < early.y);
    // It slows: the first quarter rises further than the last.
    assert!(-early.y > late.y - offset(LIFE * 0.75, right).y);
    assert_eq!(fade(0.0), 1.0);
    assert!(fade(LIFE * 0.75) < 1.0);
    assert_eq!(fade(LIFE), 0.0);
}

#[test]
fn only_criticals_pop() {
    assert_eq!(scale(0.09, false), 1.0);
    assert!(scale(0.09, true) > 1.3);
    assert_eq!(scale(0.5, true), 1.0);
}
