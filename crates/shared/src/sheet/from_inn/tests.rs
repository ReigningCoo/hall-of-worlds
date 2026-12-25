use super::*;
use crate::bonus::EndsOn;
use crate::herb::Stat;

const KIND: CreatureKind = CreatureKind::Human;

fn situation() -> Situation<'static> {
    Situation {
        worn: &[],
        playtime: 0,
        refill: 1000,
    }
}

/// Takes something laying `source` on, of the inn's or not.
fn take(sheet: &mut Sheet, source: Source, inns: bool, now: u64) {
    let before = sheet.before_taking();
    let effect = Effect {
        source,
        bonuses: Vec::new(),
        start: now,
        end: Some(now + 10_000),
        ends_on: EndsOn::NOTHING,
    };
    sheet.add_effect(effect, situation(), now);
    sheet.note_taken(&before, inns, KIND, now);
}

fn drink(sheet: &mut Sheet, milli: u32, inns: bool, now: u64) {
    let before = sheet.before_taking();
    sheet.drink_alcohol(milli, KIND, situation(), now);
    sheet.note_taken(&before, inns, KIND, now);
}

#[test]
fn only_what_the_inns_food_did_ends() {
    let mut sheet = Sheet::new(KIND);
    let toughness = Source::Potion(Stat::ALL[0]);
    take(&mut sheet, Source::WellFed, true, 10);
    take(&mut sheet, toughness, false, 11);
    assert!(sheet.leave_inns_effects(KIND, situation(), 12));
    let left: Vec<Source> = sheet.effects.0.iter().map(|effect| effect.source).collect();
    assert_eq!(left, [toughness]);
    assert!(!sheet.leave_inns_effects(KIND, situation(), 13), "once");
}

#[test]
fn ones_own_in_place_of_the_inns_stays() {
    let mut sheet = Sheet::new(KIND);
    take(&mut sheet, Source::WellFed, true, 10);
    take(&mut sheet, Source::WellFed, false, 11);
    sheet.leave_inns_effects(KIND, situation(), 12);
    assert_eq!(sheet.effects.0.len(), 1);
}

#[test]
fn only_ones_own_alcohol_is_left() {
    let (mut own, mut both) = (Sheet::new(KIND), Sheet::new(KIND));
    for (now, milli, inns) in [(10, 1000, false), (20, 9000, true), (30, 2000, false)] {
        drink(&mut both, milli, inns, now);
        if !inns {
            drink(&mut own, milli, inns, now);
        }
    }
    assert!(both.alcohol.milli > own.alcohol.milli);
    both.leave_inns_effects(KIND, situation(), 40);
    assert_eq!(both.alcohol, own.alcohol);
    assert_eq!(both.alcohol_stage(), own.alcohol_stage());
}

#[test]
fn a_player_is_not_told_of_it() {
    let mut sheet = Sheet::new(KIND);
    take(&mut sheet, Source::WellFed, true, 10);
    assert_eq!(sheet.as_sent().from_inn, FromInn::default());
}
