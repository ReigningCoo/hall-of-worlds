use shared::lang::{Lang, Language};
use shared::protocol::{AnyQuest, InnEntry, QuestState};
use shared::tutorial::InnQuest;

use super::inn::inn_done_steps;
use super::{
    InnBook, QuestBook, Whereabouts, followed_quest, inn_objective, inn_reward_line,
    inn_step_lines, inn_told, way_to_garrick,
};

fn entry(quest: InnQuest, state: QuestState, counts: Vec<u32>) -> InnEntry {
    InnEntry {
        quest,
        state,
        counts,
    }
}

fn book(entries: Vec<InnEntry>, tracked: Option<InnQuest>) -> InnBook {
    InnBook {
        entries: entries.into_iter().map(|e| (e.quest, e)).collect(),
        tracked,
    }
}

#[test]
fn garricks_quest_is_followed_when_tracked_or_nothing_else_is() {
    let towns = QuestBook::default();
    let cooking = entry(InnQuest::Cooking, QuestState::Taken, vec![1, 0, 0, 0]);
    let room = entry(InnQuest::Room, QuestState::Done, vec![]);
    let inn = book(vec![room.clone(), cooking.clone()], None);
    let followed = followed_quest(&towns, &inn);
    assert_eq!(followed, Some(AnyQuest::Inn(InnQuest::Cooking)));
    let done = book(vec![room], Some(InnQuest::Room));
    assert_eq!(followed_quest(&towns, &done), None, "nothing under way");
}

#[test]
fn steps_are_done_in_turn_and_the_next_is_the_objective() {
    let lang = Lang::new(Language::English);
    let cooking = entry(InnQuest::Cooking, QuestState::Taken, vec![1, 1, 0, 0]);
    assert_eq!(inn_done_steps(&cooking), vec![true, true, false, false]);
    let next = inn_objective(&lang, &cooking).unwrap();
    assert_eq!(next, "Cook Egg Drop Soup at a Range or Hearth");
    let lines = inn_step_lines(&lang, &cooking);
    assert_eq!(lines.len(), 4);
    assert!(!lines.iter().any(|line| line.contains('{')), "{lines:?}");
    let room = entry(InnQuest::Room, QuestState::Taken, vec![2]);
    let chest = inn_objective(&lang, &room).unwrap();
    assert!(chest.ends_with("2/4"), "{chest}");
}

#[test]
fn every_quest_has_its_words() {
    let lang = Lang::new(Language::English);
    for quest in InnQuest::ALL.into_iter().filter(|q| q.is_offered()) {
        for when in ["title", "offer", "under-way", "done", "reward"] {
            let id = format!("inn-quest-{}-{when}", quest.key());
            assert!(lang.has(&id), "{id}");
        }
        assert!(inn_reward_line(&lang, quest).is_some());
    }
    for quest in InnQuest::ALL.into_iter().filter(|q| q.is_story()) {
        for when in ["title", "offer", "under-way", "done"] {
            let id = format!("inn-quest-{}-{when}", quest.key());
            assert!(lang.has(&id), "{id}");
        }
        assert!(inn_told(&lang, quest).len() > 1);
        assert_eq!(inn_reward_line(&lang, quest), None);
    }
}

#[test]
fn the_storys_quest_is_followed_when_chosen_or_alone() {
    let towns = QuestBook::default();
    let gates = entry(InnQuest::BrokenGates, QuestState::Ready, vec![]);
    let hall = entry(InnQuest::Hall, QuestState::Taken, vec![0, 0, 0]);
    let followed = |inn: &InnBook| followed_quest(&towns, inn);
    let story = Some(AnyQuest::Inn(InnQuest::BrokenGates));
    assert_eq!(followed(&book(vec![gates.clone()], None)), story);
    let both = vec![gates, hall];
    let chain = Some(AnyQuest::Inn(InnQuest::Hall));
    assert_eq!(followed(&book(both.clone(), None)), chain);
    let chosen = book(both, Some(InnQuest::BrokenGates));
    assert_eq!(followed(&chosen), story);
}

#[test]
fn the_way_to_garrick_gets_shorter_nearer_him() {
    let lang = Lang::new(Language::English);
    let left = |from| way_to_garrick(&lang, from);
    let planet = left(Whereabouts::Planet);
    assert_eq!(planet.len(), 3);
    assert_eq!(left(Whereabouts::Hall), planet[1..]);
    assert_eq!(left(Whereabouts::Inn), planet[2..]);
    assert!(!planet.iter().any(|line| line.starts_with("inn-")));
}
