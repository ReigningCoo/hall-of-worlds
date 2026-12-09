use super::*;
use crate::spell::{HASTED, LIT, Part};

fn timed(part: Part, start: u64, end: u64, bonuses: Vec<Bonus>) -> Effect {
    Effect {
        source: Source::Spell(part),
        bonuses,
        start,
        end: Some(end),
        ends_on: EndsOn::NOTHING,
    }
}

#[test]
fn a_spell_cast_again_adds_its_time_and_keeps_the_stronger() {
    let mut effects = Effects::default();
    let strong = Bonus::percent(Stat::Speed, 40 * PER_CENT);
    let weak = Bonus::percent(Stat::Speed, 20 * PER_CENT);
    effects.add(timed(HASTED, 0, 100, vec![strong]));
    effects.add(timed(HASTED, 40, 140, vec![weak]));
    assert_eq!(effects.0.len(), 1);
    assert_eq!(effects.0[0].end, Some(200), "100 new and 60 left");
    assert_eq!(effects.0[0].bonuses, vec![strong]);
}

#[test]
fn an_ended_spell_adds_nothing_and_others_still_replace() {
    let mut effects = Effects::default();
    effects.add(timed(LIT, 0, 100, Vec::new()));
    effects.add(timed(LIT, 150, 250, Vec::new()));
    assert_eq!(effects.0[0].end, Some(250));
    effects.add(Effect {
        source: Source::Poison,
        bonuses: Vec::new(),
        start: 0,
        end: Some(100),
        ends_on: EndsOn::NOTHING,
    });
    effects.add(Effect {
        source: Source::Poison,
        bonuses: Vec::new(),
        start: 50,
        end: Some(150),
        ends_on: EndsOn::NOTHING,
    });
    let poison = effects
        .0
        .iter()
        .find(|e| e.source == Source::Poison)
        .unwrap();
    assert_eq!(poison.end, Some(150), "poisoning again starts it again");
}
