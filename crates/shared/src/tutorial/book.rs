//! `TutorialBook`: how far one character is through Garrick's quests. Kept
//! on the character (the inn is the same from every planet), loaded empty
//! from saves made before it.

use serde::{Deserialize, Serialize};

use super::deed::Deed;
use super::quest::InnQuest;

/// One character's tutorial: the quest under way, how far along each of its
/// steps is, and the quests done. One quest at a time, in the chain's order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TutorialBook {
    /// The quest under way, if any.
    #[serde(default)]
    pub taken: Option<InnQuest>,
    /// How far along each of its steps is, in order.
    #[serde(default)]
    pub counts: Vec<u32>,
    /// The quests done (the welcome note once read), in the order done.
    #[serde(default)]
    pub done: Vec<InnQuest>,
    /// The story's quest under way, beside the chain's. It has no steps: it
    /// is ready to hand in from the start.
    #[serde(default)]
    pub story: Option<InnQuest>,
    /// The story's quest was given up: it isn't begun again until they next
    /// leave the inn (`Deed::ReachedHall`).
    #[serde(default)]
    pub story_given_up: bool,
}

/// Where a character stands with Garrick, for his marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TutorialStage {
    /// He has this quest to offer ("!").
    Offered(InnQuest),
    /// This one is under way ("?" in grey).
    UnderWay(InnQuest),
    /// This one is ready to hand in ("?").
    Ready(InnQuest),
    /// Every quest of the chain is done: nothing over him.
    Finished,
}

impl TutorialBook {
    /// Whether this quest is done.
    pub fn is_done(&self, quest: InnQuest) -> bool {
        self.done.contains(&quest)
    }

    /// The quest Garrick offers now: the first not done after the note, while
    /// none is under way. Characters who never read the note (made before
    /// it) are offered the first all the same.
    pub fn offered(&self) -> Option<InnQuest> {
        if self.taken.is_some() {
            return None;
        }
        InnQuest::chain().find(|quest| quest.is_offered() && !self.is_done(*quest))
    }

    /// Whether this quest is under way, ready or not.
    pub fn is_under_way(&self, quest: InnQuest) -> bool {
        self.taken == Some(quest) || self.story == Some(quest)
    }

    /// The story's quest begins, if it is neither done, under way nor just
    /// given up. Whether it did.
    pub fn begin_story(&mut self, quest: InnQuest) -> bool {
        let begins = quest.is_story()
            && self.story.is_none()
            && !self.story_given_up
            && !self.is_done(quest);
        if begins {
            self.story = Some(quest);
        }
        begins
    }

    /// Where the character stands, for Garrick's marker and what he talks of
    /// first: the story's quest, then the chain's.
    pub fn stage(&self) -> TutorialStage {
        if let Some(quest) = self.story {
            return TutorialStage::Ready(quest);
        }
        match (self.taken, self.offered()) {
            (Some(quest), _) if self.is_ready() => TutorialStage::Ready(quest),
            (Some(quest), _) => TutorialStage::UnderWay(quest),
            (None, Some(quest)) => TutorialStage::Offered(quest),
            (None, None) => TutorialStage::Finished,
        }
    }

    /// The welcome note closed: it is done, and the first quest is taken if
    /// none is under way. Whether anything changed.
    pub fn read_welcome(&mut self) -> bool {
        if self.is_done(InnQuest::Welcome) {
            return false;
        }
        self.done.push(InnQuest::Welcome);
        if self.offered() == Some(InnQuest::Room) {
            self.take(InnQuest::Room);
        }
        true
    }

    /// Take the quest on offer, if it is this one.
    pub fn take(&mut self, quest: InnQuest) -> bool {
        if self.offered() != Some(quest) {
            return false;
        }
        self.taken = Some(quest);
        self.counts = vec![0; quest.chapter().steps.len()];
        true
    }

    /// The step under way: the first not yet done.
    pub fn step_at(&self) -> Option<usize> {
        let quest = self.taken?;
        let steps = quest.chapter().steps;
        steps
            .iter()
            .enumerate()
            .find(|(at, step)| self.counts.get(*at).copied().unwrap_or(0) < step.count)
            .map(|(at, _)| at)
    }

    /// Something was done: the step under way moves on if it waits for it.
    /// Whether it did.
    pub fn deed(&mut self, deed: &Deed) -> bool {
        if *deed == Deed::ReachedHall {
            self.story_given_up = false;
        }
        let (Some(quest), Some(at)) = (self.taken, self.step_at()) else {
            return false;
        };
        if quest.chapter().steps[at].deed != *deed {
            return false;
        }
        if self.counts.len() <= at {
            self.counts.resize(at + 1, 0);
        }
        self.counts[at] += 1;
        true
    }

    /// Whether the chain's quest under way has every step done.
    pub fn is_ready(&self) -> bool {
        self.taken.is_some() && self.step_at().is_none()
    }

    /// Whether this quest can be handed in now.
    pub fn can_turn_in(&self, quest: InnQuest) -> bool {
        self.story == Some(quest) || (self.taken == Some(quest) && self.is_ready())
    }

    /// Hand in this quest, if it is under way and ready.
    pub fn turn_in(&mut self, quest: InnQuest) -> bool {
        if self.story == Some(quest) {
            self.story = None;
            self.done.push(quest);
            return true;
        }
        if self.taken != Some(quest) || !self.is_ready() {
            return false;
        }
        self.taken = None;
        self.counts.clear();
        self.done.push(quest);
        true
    }

    /// Give up this quest, if it is under way: Garrick offers the chain's
    /// again from the start, and the story's begins again as it first did.
    pub fn abandon(&mut self, quest: InnQuest) -> bool {
        if self.story == Some(quest) {
            self.story = None;
            self.story_given_up = true;
            return true;
        }
        if self.taken != Some(quest) {
            return false;
        }
        self.taken = None;
        self.counts.clear();
        true
    }
}
