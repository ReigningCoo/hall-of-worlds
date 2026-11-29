//! Recognising a made thing's effects without its herbs.

use super::*;
use crate::fungus::{Fungi, FungusKnowledge};
use crate::herb::{HerbKnowledge, Herbs, Stat};
use crate::potion::{Contents, Dose};

fn dose(stat: Stat, step: i16) -> Dose {
    Dose { stat, step }
}

#[test]
fn nothing_known_sees_nothing() {
    let herbs = Herbs::built_in();
    let (h, f) = (HerbKnowledge::default(), FungusKnowledge::default());
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    let contents = Contents::new([dose(Stat::Strength, 4), dose(Stat::Health, -2)]);
    let seen = seen_on_item(&contents, known, &herbs, Fungi::built_in());
    assert_eq!(seen, vec![Seen::Unknown, Seen::Unknown]);
}

#[test]
fn an_effect_known_on_any_herb_is_seen() {
    let herbs = Herbs::built_in();
    let def = herbs.iter().next().unwrap();
    let effect = def.effects[0];
    let mut h = HerbKnowledge::default();
    h.learn_effect(&def.key, 0);
    let f = FungusKnowledge::default();
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    // Either way: a lowering potion is recognised from a raising herb.
    let theirs = dose(effect.stat, -3);
    let other = Stat::ALL.into_iter().find(|&stat| {
        stat != effect.stat
            && !def.effects.iter().any(|e| e.stat == stat)
            && !matches!(stat, Stat::Darkvision)
    });
    let contents = Contents::new([theirs].into_iter().chain(other.map(|s| dose(s, 1))));
    let seen = seen_on_item(&contents, known, &herbs, Fungi::built_in());
    assert!(seen.contains(&Seen::Known(theirs)));
    if let Some(other) = other {
        let index = contents
            .doses()
            .iter()
            .position(|d| d.stat == other)
            .unwrap();
        assert_eq!(seen[index], Seen::Unknown);
    }
}

#[test]
fn a_fungus_effect_counts_too() {
    let herbs = Herbs::built_in();
    let table = Fungi::built_in();
    let def = table.iter().find(|def| !def.herb.is_empty()).unwrap();
    let h = HerbKnowledge::default();
    let mut f = FungusKnowledge::default();
    f.learn_effect(&def.key, 0);
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    assert!(recognises(dose(def.herb[0].stat, 2), known, &herbs, table));
}

#[test]
fn darkvision_is_known_by_perception() {
    let herbs = Herbs::built_in();
    let def = herbs
        .iter()
        .find(|def| def.effects.iter().any(|e| e.stat == Stat::Perception));
    let def = def.unwrap();
    let n = def
        .effects
        .iter()
        .position(|e| e.stat == Stat::Perception)
        .unwrap();
    let mut h = HerbKnowledge::default();
    h.learn_effect(&def.key, n);
    let f = FungusKnowledge::default();
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    assert!(recognises(
        dose(Stat::Darkvision, 2),
        known,
        &herbs,
        Fungi::built_in()
    ));
}
