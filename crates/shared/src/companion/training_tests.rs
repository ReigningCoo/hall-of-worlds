use super::training::{LEARNED, session_gain};
use super::*;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::lang::{Lang, Language};
use crate::protocol::CharacterId;

fn pet() -> Companion {
    Companion::pet(
        Id::for_test(2),
        CharacterId(Id::for_test(1)),
        "Brindle".into(),
    )
}

#[test]
fn intellect_caps_the_tricks() {
    let most: Vec<usize> = [0, 9, 15, 25, 35, 40, 45, 90]
        .into_iter()
        .map(tricks_most)
        .collect();
    assert_eq!(most, [1, 1, 1, 2, 3, 4, 4, 4]);
}

#[test]
fn sessions_gain_more_with_skill_and_wits() {
    assert_eq!(session_gain(0, 0), 10);
    assert!(session_gain(0, 40) < session_gain(100, 40));
    assert_eq!(session_gain(400, 400), 50);
}

#[test]
fn sessions_add_up_to_a_trick_learned() {
    let mut pet = pet();
    assert_eq!(pet.train(Trick::Scout, 40), Trained::Progress(40));
    assert_eq!(pet.progress(Trick::Scout), 40);
    assert_eq!(pet.train(Trick::Scout, 40), Trained::Progress(80));
    assert_eq!(pet.train(Trick::Scout, 40), Trained::Learned);
    assert!(pet.knows(Trick::Scout));
    assert!(pet.training.is_empty());
    assert_eq!(pet.progress(Trick::Scout), LEARNED);
}

#[test]
fn only_pets_train_within_their_wits() {
    let mut pet = pet();
    assert_eq!(pet.may_train(Trick::Scout, 15), Ok(()));
    pet.train(Trick::Scout, LEARNED);
    assert_eq!(
        pet.may_train(Trick::Scout, 15),
        Err(CompanionRefusal::KnowsTrick)
    );
    assert_eq!(
        pet.may_train(Trick::Search, 15),
        Err(CompanionRefusal::TooManyTricks { most: 1 })
    );
    assert_eq!(pet.may_train(Trick::Search, 25), Ok(()));
    let hireling = Companion::hireling(Id::for_test(3), pet.owner, "Tom".into(), Pay::default());
    assert_eq!(
        hireling.may_train(Trick::Scout, 100),
        Err(CompanionRefusal::NotPet)
    );
}

#[test]
fn only_known_tricks_are_taken_up() {
    let mut pet = pet();
    assert_eq!(
        pet.take_up(Some(Trick::FetchCoins)),
        Err(CompanionRefusal::UnknownTrick)
    );
    pet.train(Trick::FetchCoins, LEARNED);
    assert_eq!(pet.take_up(Some(Trick::FetchCoins)), Ok(()));
    assert_eq!(pet.trick, Some(Trick::FetchCoins));
    assert_eq!(pet.take_up(None), Ok(()));
    assert_eq!(pet.trick, None);
}

#[test]
fn ways_are_the_nearest_of_eight() {
    assert_eq!(Compass::of(0, 0), None);
    assert_eq!(Compass::of(0, -5), Some(Compass::North));
    assert_eq!(Compass::of(1, -5), Some(Compass::North));
    assert_eq!(Compass::of(5, -5), Some(Compass::NorthEast));
    assert_eq!(Compass::of(5, 1), Some(Compass::East));
    assert_eq!(Compass::of(-3, 4), Some(Compass::SouthWest));
    assert_eq!(Compass::of(-6, 0), Some(Compass::West));
}

#[test]
fn every_report_and_session_is_worded() {
    let lang = Lang::new(Language::English);
    let reports = [
        TrickReport::Fetched { copper: 10_205 },
        TrickReport::Scouted {
            way: Some(Compass::East),
            seen: vec![(CreatureKind::Wolf, 3)],
        },
        TrickReport::Scouted {
            way: None,
            seen: Vec::new(),
        },
        TrickReport::Smelled {
            kind: CreatureKind::Wolf,
            way: Compass::North,
            cells: 12,
        },
        TrickReport::Found,
    ];
    for report in reports {
        let words = report.text("Brindle", &lang);
        assert!(words.is_ok(), "{report:?}: {words:?}");
    }
    let fetched = TrickReport::Fetched { copper: 10_205 }.text("Brindle", &lang);
    assert_eq!(
        fetched.unwrap(),
        "Brindle brings you 1 gold, 2 silver, 5 copper."
    );
    for outcome in [
        Trained::Progress(40),
        Trained::Learned,
        Trained::Interrupted,
    ] {
        let words = outcome.text("Brindle", Trick::Scout, &lang);
        assert!(words.is_ok(), "{outcome:?}: {words:?}");
    }
}
