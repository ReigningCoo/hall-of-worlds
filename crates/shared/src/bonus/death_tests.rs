//! What dying ends, and what goes on.

use super::*;
use crate::bonus::{Bonus, EndsOn};
use crate::coating::Wound;
use crate::herb;
use crate::spell::{BLESSED, HASTED};

fn from(source: Source) -> Effect {
    Effect {
        source,
        bonuses: Vec::new(),
        start: 0,
        end: None,
        ends_on: EndsOn::NOTHING,
    }
}

#[test]
fn bad_effects_end_and_good_ones_go_on() {
    for bad in [
        Source::Poison,
        Source::Coated(Wound::Draining),
        Source::Spell(POISONED),
        Source::Spell(FRIGHTENED),
        Source::DefendRecharge,
        Source::Alcohol(Stage::Collapsed),
    ] {
        assert!(from(bad).ends_at_death(), "{bad:?}");
    }
    for good in [
        Source::WellFed,
        Source::Dev,
        Source::Potion(herb::Stat::Health),
        Source::Alcohol(Stage::VeryDrunk),
        Source::Spell(HASTED),
        Source::Spell(BLESSED),
    ] {
        assert!(!from(good).ends_at_death(), "{good:?}");
    }
}

#[test]
fn whatever_drains_health_ends() {
    let mut potion = from(Source::Potion(herb::Stat::Health));
    potion.bonuses = vec![Bonus::flat(Stat::Drain(Vital::Health), 500)];
    assert!(potion.ends_at_death());
}
