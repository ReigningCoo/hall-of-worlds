//! Pets' tricks on the client: the row's dropdowns, Tricks ▸, the training
//! bar and the words of what pets tell.

use shared::companion::{
    Companion, CompanionAsk, CompanionNews, CompanionRefusal, Owned, Trained, Trick, TrickReport,
};
use shared::id::Id;
use shared::protocol::CharacterId;

use super::fab_tricks::{trick_items, trick_key};
use super::input::ask_of;
use super::read::take;
use super::tricks::{TRAIN_KEY, bar_end, train_bar, train_options, trick_of, trick_options};
use crate::common::companions::OwnCompanions;
use crate::common::{FabState, ProgressAsk};
use crate::dom::UiValue;

fn rex() -> OwnCompanions {
    let (id, owner) = (Id::for_test(2), CharacterId(Id::for_test(1)));
    let mut companion = Companion::pet(id, owner, "Rex".into());
    companion.learn(Trick::Scout);
    companion.train(Trick::FetchCoins, 40);
    let one = Owned {
        companion,
        look: crate::common::member(2, "Rex").look,
        with_you: true,
        waiting: false,
        kit: None,
    };
    OwnCompanions { owned: vec![one] }
}

fn choice(value: &str) -> UiValue {
    UiValue::Choice {
        index: 0,
        value: value.to_owned(),
    }
}

fn lang() -> shared::lang::Lang {
    shared::lang::Lang::new(shared::lang::Language::English)
}

#[test]
fn a_pets_row_offers_the_tricks_it_knows_and_those_to_train() {
    let owned = rex();
    let one = &owned.owned[0];
    let words =
        |lines: Vec<(String, String)>| lines.into_iter().map(|(_, w)| w).collect::<Vec<_>>();
    assert_eq!(words(trick_options(one)), ["No trick", "Scout"]);
    assert_eq!(
        words(train_options(one)),
        [
            "Train...",
            "Fetch coins (40%)",
            "Search and track (0%)",
            "Guard spot (0%)"
        ]
    );
    assert_eq!(trick_of("none"), Some(None));
    assert_eq!(trick_of("1"), Some(Some(Trick::Scout)));
    assert_eq!(trick_of("train"), None);
}

#[test]
fn the_dropdowns_ask_for_a_trick_or_a_session() {
    let owned = rex();
    let rows = [Id::for_test(2)];
    let who = rows[0];
    let scout = ask_of(&rows, &owned, "trick", Some(0), &choice("1"));
    assert_eq!(
        scout,
        Some(CompanionAsk::Trick {
            who,
            trick: Some(Trick::Scout)
        })
    );
    // Already doing none.
    assert_eq!(
        ask_of(&rows, &owned, "trick", Some(0), &choice("none")),
        None
    );
    let train = ask_of(&rows, &owned, "train", Some(0), &choice("0"));
    assert_eq!(
        train,
        Some(CompanionAsk::Train {
            who,
            trick: Trick::FetchCoins
        })
    );
    assert_eq!(
        ask_of(&rows, &owned, "train", Some(0), &choice("train")),
        None
    );
}

#[test]
fn training_opens_a_bar_the_servers_word_ends() {
    let owned = rex();
    let who = Id::for_test(2);
    let ask = CompanionAsk::Train {
        who,
        trick: Trick::GuardSpot,
    };
    let Some(ProgressAsk::Open { key, text, .. }) = train_bar(&ask, &owned, 1.0) else {
        panic!("a bar");
    };
    assert_eq!(
        (key.as_str(), text.as_str()),
        (TRAIN_KEY, "Training Rex to guard a spot")
    );
    let landed = CompanionNews::Trained {
        who,
        trick: Trick::GuardSpot,
        outcome: Trained::Progress(20),
    };
    assert_eq!(
        bar_end(&landed),
        Some(ProgressAsk::Finish(TRAIN_KEY.into()))
    );
    let broken = CompanionNews::Trained {
        who,
        trick: Trick::GuardSpot,
        outcome: Trained::Interrupted,
    };
    assert_eq!(
        bar_end(&broken),
        Some(ProgressAsk::Cancel(TRAIN_KEY.into()))
    );
    let refused = CompanionNews::Refused(CompanionRefusal::NotBeside);
    assert_eq!(
        bar_end(&refused),
        Some(ProgressAsk::Cancel(TRAIN_KEY.into()))
    );
}

#[test]
fn what_a_pet_tells_is_said() {
    let mut owned = rex();
    let who = Id::for_test(2);
    let report = CompanionNews::Report {
        who,
        report: TrickReport::Fetched { copper: 3 },
    };
    let said = take(&mut owned, &report, &lang()).expect("said");
    assert!(said.contains("Rex") && said.contains("3 copper"), "{said}");
    let learned = CompanionNews::Trained {
        who,
        trick: Trick::Scout,
        outcome: Trained::Learned,
    };
    let said = take(&mut owned, &learned, &lang()).expect("said");
    assert!(said.contains("Rex"), "{said}");
}

#[test]
fn tricks_in_the_menu_grey_the_one_it_does() {
    let items = trick_items(&[Trick::Scout, Trick::Search], Some(Trick::Scout));
    let keys: Vec<_> = items.iter().map(|item| item.key.clone()).collect();
    assert_eq!(
        keys,
        [
            trick_key(None),
            trick_key(Some(Trick::Scout)),
            trick_key(Some(Trick::Search))
        ]
    );
    assert!(matches!(items[1].state, FabState::Unable(_)));
    assert!(matches!(items[0].state, FabState::Ready));
}
