//! What a client asks of quests is answered by where it is and what it has
//! taken: nothing is worked out for any other.

use shared::poi::ChunkPos;
use shared::protocol::{QuestAsk, QuestNews, QuestRefusal, ServerMessage};
use shared::quest::{DungeonWay, Quest, QuestId, SECONDS_PER_DAY, Slot, daily_givers, utc_day};

use super::accept::accept;
use super::ask::answer_quest;
use super::cache;
use super::dungeon_tests::{a_dungeon, a_dungeon_where};
use super::tests::{NOW, a_town};
use crate::connections::tests::TestClient;

/// Lets every town worked out so far go.
fn forget_towns(test: &mut TestClient) {
    test.world.quests.forget_towns();
}

/// Into the quest's town, before its giver's door.
fn to_its_door(test: &mut TestClient, town: ChunkPos, quest: &Quest) {
    let found = cache::town(&mut test.world, town).expect("a town");
    let look = (found.buildings.iter()).find(|look| look.id == quest.building);
    let look = look.expect("its giver's building");
    let front = (look.door.0 + look.faces.0, look.door.1 + look.faces.1);
    let (client, world) = (&mut test.client, &mut test.world);
    assert!(crate::sites::test_enter_poi(client, world, found.poi, 0));
    client.visit.as_mut().unwrap().move_for_test(front);
}

fn refused(test: &mut TestClient, wanted: QuestRefusal) -> bool {
    test.send(&[]).iter().any(
        |told| matches!(told, ServerMessage::Quest(QuestNews::Refused { why, .. }) if *why == wanted),
    )
}

#[test]
fn a_town_they_are_not_in_is_not_worked_out() {
    let mut test = TestClient::new();
    let (town, quest) = a_town(&mut test);
    forget_towns(&mut test);
    for ask in [
        QuestAsk::Accept(quest.id),
        QuestAsk::TurnIn(quest.id),
        QuestAsk::Enter(quest.id),
        QuestAsk::Abandon(quest.id),
    ] {
        assert!(answer_quest(&mut test.client, &mut test.world, ask.clone()));
        assert!(test.world.quests.kept(town).is_none(), "{ask:?}");
    }
    assert!(refused(&mut test, QuestRefusal::NotReady), "nothing taken");
}

#[test]
fn a_town_is_kept_once_however_its_chunk_is_written() {
    let mut test = TestClient::new();
    let (town, _) = a_town(&mut test);
    let columns = (1..).find(|&columns| {
        let round = ChunkPos {
            x: town.x + columns,
            y: town.y,
        };
        (test.world.pois.in_chunk(round)).is_some_and(|poi| poi.chunk == town)
    });
    let round = ChunkPos {
        x: town.x + columns.unwrap(),
        y: town.y,
    };
    forget_towns(&mut test);
    assert_eq!(cache::town(&mut test.world, round).unwrap().poi.chunk, town);
    assert!(test.world.quests.kept(town).is_some());
    assert!(test.world.quests.kept(round).is_none());
}

#[test]
fn a_quest_is_taken_and_handed_in_at_its_givers_door() {
    let mut test = TestClient::new();
    // One that leaves them at the door, and asks for nothing carried.
    let (town, quest) = a_dungeon_where(&mut test, |quest| {
        quest.dungeon.is_none() && quest.steps.iter().all(|step| step.herb.is_none())
    });
    to_its_door(&mut test, town.chunk, &quest);
    let (client, world) = (&mut test.client, &mut test.world);
    assert!(answer_quest(client, world, QuestAsk::Accept(quest.id)));
    assert!(client.character.quests.taken.contains_key(&quest.id));
    for step in 0..quest.steps.len() {
        super::progress::complete_step(client, world, quest.id, step);
    }
    client.inventory.items.clear();
    assert!(answer_quest(client, world, QuestAsk::TurnIn(quest.id)));
    let done = client.character.quests.done.contains_key(&quest.id);
    assert!(done, "{:?}", test.send(&[]));
}

#[test]
fn a_cellar_is_entered_from_its_givers_door() {
    let mut test = TestClient::new();
    let (town, quest) = a_dungeon(&mut test, DungeonWay::Cellar);
    to_its_door(&mut test, town.chunk, &quest);
    assert!(accept(
        &mut test.client,
        &mut test.world,
        quest.id,
        NOW,
        false
    ));
    assert!(super::dungeon::in_copy_of(&test.client, quest.id));
    assert!(crate::sites::leave_dungeon(
        &mut test.client,
        &mut test.world
    ));
    let enter = QuestAsk::Enter(quest.id);
    assert!(answer_quest(&mut test.client, &mut test.world, enter));
    assert!(super::dungeon::in_copy_of(&test.client, quest.id));
}

#[test]
fn only_todays_daily_is_taken_and_yesterdays_still_handed_in() {
    let mut test = TestClient::new();
    let (town, _) = a_town(&mut test);
    let found = cache::town(&mut test.world, town).unwrap();
    let Some(&building) = daily_givers(&found.poi, &found.buildings).first() else {
        panic!("a town with dailies");
    };
    let of_day = |day: i64| QuestId {
        town,
        slot: Slot::Daily { building, day },
    };
    let today = utc_day(NOW);
    let (client, world) = (&mut test.client, &mut test.world);
    for day in [today - 1, today + 1, today + 400] {
        assert!(accept(client, world, of_day(day), NOW, false));
        assert!(client.character.quests.taken.is_empty());
        assert!(!world.quests.keeps_daily(town, building, day), "{day}");
    }
    let id = of_day(today);
    assert!(accept(client, world, id, NOW, false));
    assert!(client.character.quests.taken.contains_key(&id));
    // Handed in after midnight.
    let steps = cache::quest(world, id).unwrap().steps.len();
    for step in 0..steps {
        super::progress::complete_step(client, world, id, step);
    }
    client.inventory.items.clear();
    let later = NOW + SECONDS_PER_DAY;
    super::turn_in::turn_in(client, world, id, later, false);
    assert!(!client.character.quests.taken.contains_key(&id));
}

#[test]
fn the_markers_go_on_leaving_their_town() {
    let mut test = TestClient::new();
    let (town, quest) = a_town(&mut test);
    let told = |test: &mut TestClient| -> Option<(ChunkPos, usize)> {
        super::follow::follow(std::slice::from_mut(&mut test.client), &mut test.world, 6);
        let answers = test.send(&[]);
        (answers.into_iter().rev()).find_map(|answer| match answer {
            ServerMessage::Quest(QuestNews::Markers { town, markers }) => {
                Some((town, markers.len()))
            }
            _ => None,
        })
    };
    to_its_door(&mut test, town, &quest);
    let (of, markers) = told(&mut test).expect("the town's markers");
    assert!(of == town && markers > 0);
    assert_eq!(told(&mut test), None, "told once");
    assert!(crate::sites::put_out(&mut test.client, &mut test.world));
    assert_eq!(told(&mut test), Some((town, 0)));
    assert_eq!(told(&mut test), None, "told once");
}
