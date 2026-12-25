//! "The Broken Gates": begun once for each character, beside the tutorial,
//! followed when nothing else is, and talked of before the chain.

use shared::protocol::{
    ClientMessage, InnAsk, InnNews, InnOffer, InnOfferState, Marker, QuestAsk, QuestState,
};
use shared::quest::QuestKind;
use shared::tutorial::{Deed, InnQuest, TutorialBook};

use shared::mob::Occupation;

use super::ask_about_gates;
use super::tests::{at, downstairs, folk, inn_news};
use crate::connections::tests::TestClient;
use crate::storage::TutorialSave;

const STORY: InnQuest = InnQuest::BrokenGates;

fn saved(test: &TestClient) -> &TutorialSave {
    &test.client.inn.tutorial.saved
}

/// Sees a dark gate: what they are told.
fn sees_one(test: &mut TestClient) -> Vec<InnNews> {
    assert!(ask_about_gates(&mut test.client));
    inn_news(&test.send(&[]))
}

fn ask(test: &mut TestClient, ask: InnAsk) -> Vec<InnNews> {
    inn_news(&test.send(&[ClientMessage::Quest(QuestAsk::Inn(ask))]))
}

fn follow(test: &mut TestClient) -> Vec<InnNews> {
    super::follow_tutorial(std::slice::from_mut(&mut test.client), &mut test.world);
    inn_news(&test.send(&[]))
}

#[test]
fn it_begins_once_and_never_again_once_done() {
    let mut test = TestClient::new();
    let told = sees_one(&mut test);
    assert!(told.contains(&InnNews::Began(STORY)), "{told:?}");
    let book = told.iter().find_map(|news| match news {
        InnNews::Book { entries, tracked } => Some((entries.clone(), *tracked)),
        _ => None,
    });
    let (entries, tracked) = book.expect("the book with it");
    let entry = entries.iter().find(|entry| entry.quest == STORY).unwrap();
    assert_eq!((entry.state, tracked), (QuestState::Ready, Some(STORY)));
    assert_eq!(sees_one(&mut test), [], "under way already");
    ask(&mut test, InnAsk::TurnIn(STORY));
    assert_eq!(saved(&test).book.story, Some(STORY), "not from outside");
    assert!(
        test.client
            .inn
            .tutorial
            .saved
            .book
            .turn_in(InnQuest::BrokenGates)
    );
    assert_eq!(sees_one(&mut test), []);
}

#[test]
fn another_quest_followed_stays_followed() {
    let mut test = TestClient::new();
    at(&mut test, InnQuest::Hall);
    sees_one(&mut test);
    assert_eq!(saved(&test).followed, None, "the tutorial's shows still");
    assert_eq!(saved(&test).book.taken, Some(InnQuest::Hall));
    ask(&mut test, InnAsk::Track(Some(STORY)));
    assert_eq!(saved(&test).followed, Some(STORY));
    ask(&mut test, InnAsk::Track(Some(InnQuest::Ale)));
    assert_eq!(saved(&test).followed, None, "not under way");
}

#[test]
fn given_up_it_waits_until_they_next_leave_the_inn() {
    let mut test = TestClient::new();
    sees_one(&mut test);
    ask(&mut test, InnAsk::Abandon(STORY));
    assert_eq!(saved(&test).book.story, None);
    assert_eq!(saved(&test).followed, None);
    assert_eq!(sees_one(&mut test), []);
    super::deed(&mut test.client, Deed::ReachedHall);
    assert!(sees_one(&mut test).contains(&InnNews::Began(STORY)));
}

#[test]
fn garrick_tells_of_it_before_his_own_quests() {
    let mut test = downstairs();
    at(&mut test, InnQuest::Ale);
    follow(&mut test);
    sees_one(&mut test);
    let told = follow(&mut test);
    let (garrick, (x, y)) = folk(&test, Occupation::Innkeeper).expect("Garrick");
    let (barkeep, _) = folk(&test, Occupation::Barkeep).expect("a barkeep");
    let ready = Marker::Ready(QuestKind::Normal);
    let markers = told.iter().find_map(|news| match news {
        InnNews::Markers(markers) => Some(markers.clone()),
        _ => None,
    });
    let markers = markers.expect("a new marker");
    // The barkeep the tutorial's step waits on keeps theirs.
    assert!(markers.contains(&(garrick, ready)) && markers.contains(&(barkeep, ready)));
    test.send(&[ClientMessage::DevTeleport { x: x + 1, y }]);
    let offer = |told: &[InnNews]| {
        told.iter().find_map(|news| match news {
            InnNews::Talk { offer, .. } => *offer,
            _ => None,
        })
    };
    let told = ask(&mut test, InnAsk::Talk { mob: garrick });
    let state = InnOfferState::Ready;
    let story = InnOffer {
        quest: STORY,
        state,
    };
    assert_eq!(offer(&told), Some(story));
    let told = ask(&mut test, InnAsk::TurnIn(STORY));
    assert!(told.contains(&InnNews::TurnedIn(STORY)), "{told:?}");
    assert_eq!(saved(&test).followed, None);
    let told = ask(&mut test, InnAsk::Talk { mob: garrick });
    assert_eq!(offer(&told).map(|offer| offer.quest), Some(InnQuest::Ale));
}

#[test]
fn a_planet_shows_the_way_back_by_a_gate_that_lets_them_through() {
    let mut test = TestClient::new();
    let gates: Vec<_> = (0..8)
        .filter_map(|entrance| test.world.gate_position(entrance))
        .collect();
    test.client.character.world_position = gates[0];
    let way = |told: Vec<InnNews>| {
        told.into_iter().find_map(|news| match news {
            InnNews::WayBack(way) => Some(way),
            _ => None,
        })
    };
    assert_eq!(way(follow(&mut test)), None, "not asked for yet");
    sees_one(&mut test);
    let gate = way(follow(&mut test)).expect("told").expect("a gate");
    assert!(gates.contains(&gate));
    let entrance = gates.iter().position(|&at| at == gate).unwrap() as u8;
    let address = shared::hall::GateAddress::for_world(test.world.seed, entrance).unwrap();
    assert!(test.client.can_cross(&test.world.dark_gates, address));
    // In the wilderness, a cell of it; in the Hall, nothing.
    test.client.character.world_position = gate;
    test.send(&[ClientMessage::Down]);
    let cell = way(follow(&mut test)).expect("told").expect("a cell");
    let (x, y) = test.client.visit.as_ref().expect("in the wild").position();
    let near = (cell.0 - x).abs().max((cell.1 - y).abs());
    assert!(near < 200, "{near}");
    let at = shared::spot::Spot::middle_of(address.place().front());
    crate::hall::enter(&mut test.client, &mut test.world, at);
    assert_eq!(way(follow(&mut test)), Some(None));
}

#[test]
fn older_saves_keep_what_they_followed_and_have_no_story() {
    let old = "(book: (taken: Some(Hall), counts: [1, 0, 0], done: [Welcome]), tracked: true)";
    let save = ron::from_str::<TutorialSave>(old).unwrap();
    let save = save.brought_up_to_date();
    assert_eq!(save.followed, Some(InnQuest::Hall));
    assert_eq!(save.book.story, None);
    let text = ron::to_string(&save).unwrap();
    assert!(!text.contains("tracked"), "{text}");
    let mut save = TutorialSave {
        book: TutorialBook::default(),
        ..save
    };
    assert!(save.book.begin_story(STORY));
    let text = ron::to_string(&save).unwrap();
    assert_eq!(ron::from_str::<TutorialSave>(&text).unwrap(), save);
}
