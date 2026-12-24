//! Deadly poisons waiting while their player is logged out.

use super::*;
use crate::creature::CreatureKind;
use crate::fungus::{Eater, Fungi, eating};
use crate::sheet::Attributes;
use crate::vitals::{Points, REFILL_TICKS};

const AWAY: u64 = 1_000_000;

fn situation() -> Situation<'static> {
    Situation {
        worn: &[],
        playtime: 0,
        refill: REFILL_TICKS,
    }
}

/// Someone who has eaten a fungus of this kind at tick 0.
fn eaten(key: &str) -> Sheet {
    let mut sheet = Sheet {
        attributes: Attributes::all(100),
        ..Sheet::new(CreatureKind::Human)
    };
    let eater = Eater {
        most_health: sheet.limits(situation(), 0).health,
        easy: false,
    };
    let effects = eating(Fungi::built_in().get(key).unwrap(), 0, eater);
    sheet.lay_on(effects, false, situation(), 0);
    sheet
}

fn health(sheet: &mut Sheet, now: u64) -> Points {
    sheet.forget_ended(situation(), now);
    sheet
        .vitals
        .at(Vital::Health, sheet.limits(situation(), now), now)
}

/// Every start and end still to come of its fungus poisons, `less` ticks
/// earlier.
fn times(sheet: &Sheet, less: u64) -> Vec<(u64, Option<u64>)> {
    (sheet.effects.0.iter())
        .chain(sheet.later.0.iter().map(|pending| &pending.effect))
        .filter(|effect| matches!(effect.source, Source::FungusPoison(_)))
        .map(|effect| (effect.start - less, effect.end.map(|end| end - less)))
        .collect()
}

#[test]
fn a_deadly_poison_still_to_start_waits() {
    let mut sheet = eaten("death_cap");
    let before = times(&sheet, 0);
    assert!(sheet.wait_poisons(situation(), 10, 10 + AWAY));
    assert!(sheet.effects.is_empty(), "not started");
    assert_eq!(times(&sheet, AWAY), before);
}

/// The same but for the last thousandth, lost to rounding when settled.
fn same(a: Points, b: Points) -> bool {
    a.milli().abs_diff(b.milli()) <= 2
}

#[test]
fn a_deadly_poison_draining_carries_on_from_where_it_was() {
    let mut sheet = eaten("death_cap");
    let worst = sheet.later.0.iter().map(|p| p.effect.start).max().unwrap();
    let left = worst + 200;
    let mut stayed = sheet.clone();
    let as_left = health(&mut stayed, left);
    assert!(as_left > Points::ZERO);
    assert!(as_left < Points::whole(stayed.limits(situation(), left).health));

    assert!(sheet.wait_poisons(situation(), left, left + AWAY));
    let back = left + AWAY;
    let now = health(&mut sheet, back);
    assert!(same(now, as_left), "neither worse nor better");
    // And from there on just as if they had stayed.
    let mut on = sheet.clone();
    let later = health(&mut stayed, left + 200);
    assert!(later < as_left);
    assert!(same(health(&mut on, back + 200), later));
}

#[test]
fn any_other_poison_runs_its_course() {
    let mut sheet = eaten("fly_agaric");
    let before = times(&sheet, 0);
    assert!(!sheet.wait_poisons(situation(), 10, 10 + AWAY));
    assert_eq!(times(&sheet, 0), before);
}
