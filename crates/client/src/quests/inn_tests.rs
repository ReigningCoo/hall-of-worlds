use shared::lang::{Lang, Language};
use shared::protocol::{AnyQuest, InnEntry, QuestState};
use shared::tutorial::InnQuest;

use super::inn::inn_done_steps;
use super::{InnBook, QuestBook, followed_quest, inn_objective, inn_reward_line, inn_step_lines};

fn entry(quest: InnQuest, state: QuestState, counts: Vec<u32>) -> InnEntry {
    InnEntry {
        quest,
        state,
        counts,
    }
}

fn book(entries: Vec<InnEntry>, tracked: bool) -> InnBook {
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
    let inn = book(vec![room.clone(), cooking.clone()], false);
    let followed = followed_quest(&towns, &inn);
    assert_eq!(followed, Some(AnyQuest::Inn(InnQuest::Cooking)));
    let done = book(vec![room], true);
    assert_eq!(followed_quest(&towns, &done), None, "nothing under way");
}

#[test]
fn steps_are_done_in_turn_and_the_next_is_the_objective() {
    let lang = Lang::new(Language::English);
    let cooking = entry(InnQuest::Cooking, QuestState::Taken, vec![1, 1, 0, 0]);
    assert_eq!(inn_done_steps(&cooking), vec![true, true, false, false]);
    let next = inn_objective(&lang, &cooking).unwrap();
    assert_eq!(next, "Cook Egg Drop Soup at the Range");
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
}
