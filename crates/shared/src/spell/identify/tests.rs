use super::*;
use crate::spell::{Filters, Step, Where, WherePart};

#[test]
fn identify_either_way_counts() {
    let plain = Spell::new(vec![Step::effects(&[(Effect::Identify, 1)])]);
    assert!(has_identify(&plain));
    let conceal = Spell::new(vec![Step::effects(&[
        (Effect::Void, 1),
        (Effect::Identify, 1),
    ])]);
    assert!(has_identify(&conceal));
}

#[test]
fn other_spells_do_not() {
    let heal = Spell::new(vec![Step::effects(&[(Effect::Heal, 1)])]);
    assert!(!has_identify(&heal));
    let touch = WherePart {
        place: Where::Touch,
        count: 1,
    };
    let touch = Step::merged(&[touch], Filters::NONE).unwrap();
    let after = Step::effects(&[(Effect::Heal, 1), (Effect::Identify, 2)]);
    assert!(has_identify(&Spell::new(vec![touch, after])));
}
