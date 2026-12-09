use super::*;
use crate::bonus::{Effect as Timed, EndsOn, Source};
use crate::energy::ACTION_TICKS_PER_SECOND;

const SECOND: u64 = ACTION_TICKS_PER_SECOND as u64;

fn spell(part: Part, seconds: u64) -> Timed {
    Timed {
        source: Source::Spell(part),
        bonuses: Vec::new(),
        start: 0,
        end: Some(seconds * SECOND),
        ends_on: EndsOn::NOTHING,
    }
}

#[test]
fn void_alone_is_one_dispel_counted_by_every_void() {
    let step = EffectStep {
        effects: vec![(Effect::Void, 2), (Effect::Void, 1)],
    };
    assert_eq!(parts(&step), vec![(Part::plain(Effect::Void), 3)]);
    assert!(acts(Outcome::Part(Part::plain(Effect::Void))).dispels);
}

#[test]
fn void_before_an_effect_still_reverses_it() {
    let step = EffectStep {
        effects: vec![(Effect::Void, 1), (Effect::Fire, 1)],
    };
    assert_eq!(parts(&step), vec![(Part::reversed(Effect::Fire), 1)]);
}

#[test]
fn two_voids_on_three_lights_leave_one() {
    let mut effects = vec![spell(LIT, 3 * LIGHT_SECONDS)];
    assert!(dispel(&mut effects, 2, 0));
    assert_eq!(effects[0].end, Some(LIGHT_SECONDS * SECOND));
    assert!(dispel(&mut effects, 1, 0));
    assert!(effects.is_empty(), "spent, so gone");
    assert!(!dispel(&mut effects, 1, 0), "nothing left to dispel");
}

#[test]
fn the_soonest_to_end_goes_first_and_others_are_spared() {
    let mut effects = vec![
        spell(LIT, LIGHT_SECONDS),
        spell(HASTED, 20),
        Timed {
            source: Source::Poison,
            ..spell(LIT, 5)
        },
    ];
    assert!(dispel(&mut effects, 1, 0));
    assert_eq!(effects.len(), 2);
    assert!(effects.iter().all(|e| e.source != Source::Spell(HASTED)));
    assert!(effects.iter().any(|e| e.source == Source::Poison));
}

#[test]
fn a_dispel_is_named_and_told() {
    let lang = crate::lang::Lang::new(crate::lang::Language::English);
    let spell = Spell::new(vec![Step::effects(&[(Effect::Void, 2)])]);
    assert_eq!(auto_name(&spell, &lang), "Dispel");
    let lines = tip_lines(&spell, None, &lang);
    assert!(
        lines.iter().any(|line| line.text.contains("2 casts' time")),
        "{lines:?}"
    );
}
