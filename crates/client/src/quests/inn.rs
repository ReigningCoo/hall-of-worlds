//! What the client knows of The Way Inn's tutorial (Garrick's quests,
//! `shared::tutorial`): the character's quests in it, whether the one under
//! way is followed, and the markers over the inn's folk, all from the server
//! (`protocol::InnNews`). Kept apart from `QuestBook`, as these are the same
//! from every planet.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{AnyQuest, InnEntry, Marker, QuestState};
use shared::tutorial::InnQuest;
use std::collections::BTreeMap;

use super::QuestBook;

/// The character's tutorial quests taken or done, as their log shows them.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct InnBook {
    pub entries: BTreeMap<InnQuest, InnEntry>,
    /// Whether the quest under way is followed under the minimap (in place
    /// of a town quest).
    pub tracked: bool,
}

impl InnBook {
    /// The quest under way (taken or ready to hand in), if any.
    pub fn under_way(&self) -> Option<&InnEntry> {
        (self.entries.values())
            .find(|entry| matches!(entry.state, QuestState::Taken | QuestState::Ready))
    }

    /// The quest under way while it is followed.
    pub fn followed(&self) -> Option<&InnEntry> {
        self.under_way().filter(|_| self.tracked)
    }
}

/// The marker over each of the inn's folk who has one, by mob id
/// (`InnNews::Markers`): Garrick's.
#[derive(Resource, Default)]
pub struct InnMarks(pub BTreeMap<Id, Marker>);

/// Which steps of a tutorial quest are done, from how far along each is.
pub fn inn_done_steps(entry: &InnEntry) -> Vec<bool> {
    let chapter = entry.quest.chapter();
    (chapter.steps.iter().enumerate())
        .map(|(at, step)| {
            entry.state == QuestState::Done
                || entry.counts.get(at).copied().unwrap_or(0) >= step.count
        })
        .collect()
}

/// The quest shown under the minimap: Garrick's while followed, else the
/// town quest followed (`QuestBook::followed`), else Garrick's under way.
pub fn followed_quest(book: &QuestBook, inn: &InnBook) -> Option<AnyQuest> {
    let inn_quest = |entry: &InnEntry| AnyQuest::Inn(entry.quest);
    (inn.followed().map(inn_quest))
        .or(book.followed().map(AnyQuest::Town))
        .or(inn.under_way().map(inn_quest))
}
