use super::*;
use crate::creature::CreatureKind;
use crate::item::ItemKind;

fn check(temper: Temper, stage: Stage, predator: bool) -> TameCheck {
    TameCheck {
        taming: 0,
        empathy: 100,
        will: 100,
        temper,
        stage,
        predator,
    }
}

#[test]
fn animals_may_be_tamed_but_not_peoples_monsters_or_fish() {
    for kind in [
        CreatureKind::Wolf,
        CreatureKind::Deer,
        CreatureKind::Sheep,
        CreatureKind::Chicken,
        CreatureKind::Fox,
    ] {
        assert_eq!(tameable(kind), Ok(()), "{kind:?}");
    }
    for kind in [
        CreatureKind::Human,
        CreatureKind::Orc,
        CreatureKind::GiantSpider,
        CreatureKind::Ooze,
        CreatureKind::Fish,
        CreatureKind::FloatingEye,
    ] {
        assert_eq!(tameable(kind), Err(Untameable::NotAnAnimal), "{kind:?}");
    }
}

#[test]
fn hostile_animals_are_too_wild() {
    for kind in CreatureKind::ALL {
        if kind.temper() == Temper::Hostile {
            assert!(tameable(kind).is_err(), "{kind:?}");
        }
    }
}

#[test]
fn predators_eat_meat_and_grazers_plants() {
    assert!(is_predator(CreatureKind::Wolf));
    assert!(!is_predator(CreatureKind::Deer));
    assert_eq!(eats(CreatureKind::Wolf), Eats::Meat);
    assert_eq!(eats(CreatureKind::Deer), Eats::Plants);
    assert_eq!(eats(CreatureKind::Sheep), Eats::Plants);
    assert_eq!(eats(CreatureKind::Pig), Eats::Both);
    assert_eq!(eats(CreatureKind::Bear), Eats::Both);
    assert!(Eats::Meat.kinds().contains(&ItemKind::Meat));
    assert!(!Eats::Plants.kinds().contains(&ItemKind::Meat));
}

#[test]
fn the_young_are_easier_and_predators_harder() {
    let adult = check(Temper::Neutral, Stage::Adult, false).chance();
    assert_eq!(adult, 40);
    assert!(check(Temper::Neutral, Stage::Young, false).chance() > adult);
    assert!(check(Temper::Neutral, Stage::Adult, true).chance() < adult);
    assert_eq!(
        check(Temper::Territorial, Stage::Adult, true).chance(),
        LEAST_CHANCE
    );
    let skilled = TameCheck {
        taming: 200,
        ..check(Temper::Friendly, Stage::Young, false)
    };
    assert_eq!(skilled.chance(), MOST_CHANCE);
}

#[test]
fn a_strong_will_is_harder() {
    let weak = TameCheck {
        will: 60,
        ..check(Temper::Neutral, Stage::Adult, false)
    };
    let strong = TameCheck {
        will: 140,
        ..check(Temper::Neutral, Stage::Adult, false)
    };
    assert!(weak.chance() > strong.chance());
}

#[test]
fn outcomes_by_the_roll() {
    let grazer = check(Temper::Neutral, Stage::Adult, false);
    assert_eq!(grazer.outcome(0), Taming::Tamed);
    assert_eq!(grazer.outcome(199), Taming::Unmoved);
    assert_eq!(grazer.outcome(50), Taming::Scared);
    let wolf = check(Temper::Neutral, Stage::Adult, true);
    assert_eq!(wolf.outcome(50), Taming::Angered);
    assert_eq!(wolf.outcome(150), Taming::Scared);
    let timid = check(Temper::Timid, Stage::Adult, false);
    assert_eq!(timid.outcome(199), Taming::Scared);
}

#[test]
fn every_outcome_is_worded() {
    let lang = crate::lang::Lang::new(crate::lang::Language::English);
    for taming in Taming::SAMPLES {
        let words = lang.render(taming.key(), &crate::lang::Args::new());
        assert!(words.is_ok(), "{taming:?}");
    }
}
