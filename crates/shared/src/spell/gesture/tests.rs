use super::*;
use crate::spell::{Filters, WherePart};

fn part(place: Where) -> WherePart {
    WherePart { place, count: 1 }
}

#[test]
fn beats_follow_every_where_and_effect_step_in_order() {
    let merged = Step::merged(
        &[part(Where::Missile), part(Where::Surround)],
        Filters::NONE,
    );
    let spell = Spell::new(vec![
        merged.expect("two wheres"),
        Step::effects(&[(Effect::Void, 1), (Effect::Fire, 1)]),
        Step::at(Where::Beam, 1),
        Step::effects(&[(Effect::Heal, 2)]),
    ]);
    assert_eq!(
        beats(&spell),
        vec![
            Beat::Send(Where::Missile),
            Beat::Send(Where::Surround),
            Beat::Flourish(Some(Effect::Void)),
            Beat::Send(Where::Beam),
            Beat::Flourish(Some(Effect::Heal)),
        ]
    );
    assert_eq!(beat_of(&spell, 0, 0), 0);
    assert_eq!(beat_of(&spell, 0, 1), 1);
    assert_eq!(beat_of(&spell, 1, 0), 2);
    assert_eq!(beat_of(&spell, 2, 0), 3);
    assert_eq!(beat_of(&spell, 3, 0), 4);
}

#[test]
fn a_spell_on_oneself_is_its_flourishes() {
    let spell = Spell::new(vec![Step::effects(&[(Effect::Heal, 1)])]);
    assert_eq!(beats(&spell), vec![Beat::Flourish(Some(Effect::Heal))]);
}
