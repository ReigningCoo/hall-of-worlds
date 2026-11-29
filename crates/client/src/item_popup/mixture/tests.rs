//! A made thing's popup shows only the effects the character recognises.

use shared::alchemy::{Form, new_mixture};
use shared::fungus::FungusKnowledge;
use shared::herb::HerbKnowledge;
use shared::id::Id;
use shared::item::ItemKind;
use shared::item_form::ItemForm;
use shared::lang::Language;
use shared::potion::{BottleForm, Liquid};

use super::*;

fn contents() -> Contents {
    Contents::new([
        Dose {
            stat: Stat::Toughness,
            step: 4,
        },
        Dose {
            stat: Stat::Health,
            step: 2,
        },
    ])
}

fn potion() -> Item {
    let mut bottle = Item::new(Id::for_test(1), ItemKind::Bottle);
    let liquid = Some(Liquid::Potion(contents()));
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(liquid, 0)));
    bottle.quality = Some(Quality::Common);
    bottle
}

/// Knowing Roseroot's first effect: Toughness.
fn knowing_toughness() -> HerbKnowledge {
    let mut known = HerbKnowledge::default();
    known.learn_effect("roseroot", 0);
    known
}

#[test]
fn nothing_known_shows_question_marks() {
    let lang = Lang::new(Language::English);
    let (h, f) = (HerbKnowledge::default(), FungusKnowledge::default());
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    let words = mixture_words(&potion(), known, &Herbs::built_in(), &lang).expect("a potion");
    assert_eq!(words.effects, vec!["?", "?"]);
}

#[test]
fn a_known_effect_says_how_long() {
    let lang = Lang::new(Language::English);
    let (h, f) = (knowing_toughness(), FungusKnowledge::default());
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    let words = mixture_words(&potion(), known, &Herbs::built_in(), &lang).expect("a potion");
    assert_eq!(words.effects.len(), 2, "{:?}", words.effects);
    assert!(
        words.effects[0].contains("Toughness"),
        "{:?}",
        words.effects
    );
    assert!(words.effects[0].contains(" s"), "{:?}", words.effects);
    assert_eq!(words.effects[1], "?");
}

#[test]
fn a_paste_shows_its_doses() {
    let lang = Lang::new(Language::English);
    let (h, f) = (knowing_toughness(), FungusKnowledge::default());
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    let paste = new_mixture(Form::Paste, contents(), Quality::Common, 1, Id::for_test(2));
    let words = mixture_words(&paste, known, &Herbs::built_in(), &lang).expect("a paste");
    assert_eq!(words.effects, vec!["Toughness +4", "?"]);
}

#[test]
fn other_things_are_not_mixtures() {
    let lang = Lang::new(Language::English);
    let (h, f) = (HerbKnowledge::default(), FungusKnowledge::default());
    let known = Known {
        herbs: &h,
        fungi: &f,
    };
    let empty = Item::new(Id::for_test(3), ItemKind::Bottle);
    assert!(mixture_words(&empty, known, &Herbs::built_in(), &lang).is_none());
}

#[test]
fn a_known_dose_doing_nothing_says_so() {
    let lang = Lang::new(Language::English);
    let herbs = Herbs::built_in();
    let def = herbs
        .iter()
        .find(|def| def.effects.iter().any(|e| e.stat == Stat::Perception))
        .expect("a herb raising Perception");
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
    let mut bottle = potion();
    let lowered = Contents::new([Dose {
        stat: Stat::Darkvision,
        step: -2,
    }]);
    let liquid = Some(Liquid::Potion(lowered));
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(liquid, 0)));
    let words = mixture_words(&bottle, known, &herbs, &lang).expect("a potion");
    assert_eq!(words.effects, vec!["Darkvision \u{2212}2: does nothing"]);
}
