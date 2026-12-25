use super::*;
use crate::quests::tests::entry;
use shared::poi::ChunkPos;
use shared::quest::{Hook, Target};

/// The places marked for a quest, with nobody escorted.
fn places(entry: &LogEntry) -> Vec<StepPlace> {
    world_places(entry, &QuestBook::default())
}

#[test]
fn the_world_map_marks_the_steps_that_can_be_done_now() {
    let cave = StepPlace::Poi(ChunkPos { x: 2, y: 1 });
    let crypt = StepPlace::Poi(ChunkPos { x: -1, y: 3 });
    assert_eq!(places(&entry(QuestState::Taken, vec![0, 0])), [cave]);
    assert_eq!(places(&entry(QuestState::Taken, vec![1, 0])), [crypt]);
}

#[test]
fn handing_in_marks_the_givers_town() {
    let ready = entry(QuestState::Ready, vec![1, 1]);
    assert_eq!(places(&ready), [StepPlace::Poi(ready.id.town)]);
    assert!(places(&entry(QuestState::Done, vec![1, 1])).is_empty());
}

#[test]
fn someone_escorted_is_pointed_to_where_they_are_then_the_way_home() {
    let mut taken = entry(QuestState::Taken, vec![0, 0]);
    let cave = ChunkPos { x: 2, y: 1 };
    taken.steps.truncate(1);
    taken.counts.truncate(1);
    taken.steps[0].target = Target::Poi {
        chunk: cave,
        hook: Hook::Escortee,
    };
    let mut book = QuestBook::default();
    assert_eq!(world_places(&taken, &book), [StepPlace::Poi(cave)]);
    book.escorting = vec![taken.id];
    let home = StepPlace::Poi(taken.id.town);
    assert_eq!(world_places(&taken, &book), [home]);
    // Left behind at a World Gate.
    book.escorting.clear();
    book.at_gates.insert(taken.id, (70, -8));
    assert_eq!(world_places(&taken, &book), [StepPlace::Gate((70, -8))]);
}

#[test]
fn a_level_shows_what_the_server_sent_for_the_quest_followed() {
    let mut app = App::new();
    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<GameView>()
        .init_resource::<QuestBook>()
        .init_resource::<LevelDots>()
        .init_resource::<InnDots>()
        .init_resource::<InnBook>()
        .init_resource::<InnWayBack>()
        .init_resource::<TrackedDots>()
        .add_systems(Update, find_tracked_dots);
    let quest = entry(QuestState::Taken, vec![0, 0]);
    let id = quest.id;
    app.world_mut()
        .resource_mut::<QuestBook>()
        .entries
        .insert(id, quest);
    app.world_mut()
        .resource_mut::<LevelDots>()
        .0
        .insert(id, vec![(3, 4)]);
    app.world_mut()
        .resource_mut::<NextState<GameView>>()
        .set(GameView::Dungeon);
    app.update();
    app.update();
    let dots = app.world().resource::<TrackedDots>();
    assert_eq!(dots.places, [(3, 4)]);
    assert_eq!(dots.rgb, crate::common::QUEST_BLUE);
    // In The Way Inn, whoever wants the player is pointed to instead.
    app.world_mut().resource_mut::<InnDots>().0 = vec![(7, 8)];
    app.update();
    let dots = app.world().resource::<TrackedDots>();
    assert_eq!(dots.places, [(7, 8)]);
    assert_eq!(dots.rgb, crate::common::QUEST_YELLOW);
    // But never on the world map.
    app.world_mut()
        .resource_mut::<NextState<GameView>>()
        .set(GameView::WorldMap);
    app.update();
    app.update();
    assert!(app.world().resource::<TrackedDots>().places.is_empty());
}
