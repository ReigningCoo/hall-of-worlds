//! Where the maps point in the inn (`dots.rs`).

use shared::inn::spots;
use shared::mob::Occupation;
use shared::protocol::{ClientMessage, InnNews};
use shared::tutorial::{InnQuest, TutorialBook};

use super::tests::{at, downstairs, folk, inn_news};
use crate::connections::tests::TestClient;

/// What the client is told to point to, if told anything.
fn told(test: &mut TestClient) -> Option<Vec<(i64, i64)>> {
    super::follow_tutorial(std::slice::from_mut(&mut test.client), &mut test.world);
    let news = inn_news(&test.send(&[]));
    news.into_iter().rev().find_map(|news| match news {
        InnNews::Dots(cells) => Some(cells),
        _ => None,
    })
}

/// Everyone of `occupation` on the player's floor.
fn all(test: &TestClient, occupation: Occupation) -> Vec<(i64, i64)> {
    let visit = test.client.visit.as_ref().unwrap();
    let mobs = &test.world.populations.0[&visit.population()].mobs;
    let mut cells: Vec<(i64, i64)> = (mobs.iter())
        .filter(|mob| (mob.title.as_ref()).is_some_and(|t| t.occupation == occupation))
        .map(|mob| mob.position)
        .collect();
    cells.sort_unstable();
    cells
}

#[test]
fn garrick_is_pointed_to_wherever_he_goes_while_he_has_a_quest() {
    let mut test = downstairs();
    let (id, first) = folk(&test, Occupation::Innkeeper).unwrap();
    assert_eq!(told(&mut test), Some(vec![first]));
    assert_eq!(told(&mut test), None, "nothing new");
    let visit = test.client.visit.as_ref().unwrap().population();
    let mobs = &mut test.world.populations.0.get_mut(&visit).unwrap().mobs;
    let garrick = mobs.iter_mut().find(|mob| mob.id == id).unwrap();
    garrick.position = (first.0 + 1, first.1);
    assert_eq!(told(&mut test), Some(vec![(first.0 + 1, first.1)]));
    // Under way he wants nothing.
    at(&mut test, InnQuest::Room);
    assert_eq!(told(&mut test), Some(Vec::new()));
}

#[test]
fn the_staff_a_step_waits_on_are_pointed_to() {
    let mut test = downstairs();
    for (quest, who) in [
        (InnQuest::Cooking, Occupation::Cook),
        (InnQuest::Ale, Occupation::Barkeep),
    ] {
        at(&mut test, quest);
        let there = all(&test, who);
        assert!(!there.is_empty());
        assert_eq!(told(&mut test), Some(there), "{who:?}");
    }
}

#[test]
fn upstairs_the_stairs_are_pointed_to_and_outside_nothing() {
    let mut test = downstairs();
    told(&mut test);
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }, ClientMessage::Up]);
    let floor = test.client.visit.as_ref().unwrap().index();
    assert_eq!(floor, shared::inn::UPSTAIRS);
    assert_eq!(told(&mut test), Some(vec![spots::STAIRS]));
    // Nobody wants them.
    at(&mut test, InnQuest::Room);
    assert_eq!(told(&mut test), Some(Vec::new()));
    test.client.inn.tutorial.saved.book = TutorialBook::default();
    assert_eq!(told(&mut test), Some(vec![spots::STAIRS]));
    test.client.visit = None;
    assert_eq!(told(&mut test), Some(Vec::new()));
}
