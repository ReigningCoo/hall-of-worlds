//! `Companion`: one owned companion as saved with its owner's character.

use serde::{Deserialize, Serialize};

use super::{CompanionKind, Job, Morale, Pay, Script, Stance, Toggles, Trick};
use crate::id::Id;
use crate::protocol::CharacterId;

/// A pet or hireling a character owns, saved with that character (never with
/// a site): it leaves the world when they log out and comes back beside them.
/// Its body (sheet, gear, Health) is its mob's, kept by the server.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companion {
    /// Its own id, which its mob goes by.
    pub id: Id,
    /// Whose it is.
    pub owner: CharacterId,
    pub kind: CompanionKind,
    /// What its owner calls it (a hireling's own name).
    pub name: String,
    pub stance: Stance,
    /// What a pet has been trained in, in order, each once; empty for people.
    pub tricks: Vec<Trick>,
    /// A hireling's script as its owner chose it: `None` for the one its
    /// skills and gear suit (always `None` for pets).
    pub script: Option<Script>,
    /// A hireling's switches (left as they start for pets).
    pub toggles: Toggles,
    /// A hireling's pay; nothing for pets and escortees.
    pub pay: Pay,
    /// A hireling's or escortee's morale; pets keep theirs at the top.
    pub morale: Morale,
    /// The trick a pet was told to do, if any (companions plan PR 9): one at
    /// a time, Scout forgotten once it is back.
    #[serde(default)]
    pub trick: Option<Trick>,
    /// Tricks a pet is being trained in and how far along each is (of
    /// `training::LEARNED`), in order; gone once learned.
    #[serde(default)]
    pub training: Vec<(Trick, u8)>,
    /// A hireling's game minutes worked towards its next day's wage
    /// (companions plan PR 11, `wages.rs`), counted while its owner plays.
    #[serde(default)]
    pub worked: u32,
    /// Copper owed of its share of coins picked up since it was last paid,
    /// settled with the next day's wage.
    #[serde(default)]
    pub owed_share: u64,
    /// What gifts to it left over towards its next point of morale, in
    /// `morale_rules::GIFT_PER_WAGE`ths of a copper (`gifts.rs`).
    #[serde(default)]
    pub gifts_left: u64,
    /// The job a hireling was hired for from a board (hireling jobs, owner
    /// 2026-12-17): its default script, and the style a spell job's magic is
    /// rolled in each time it is made. `None` for the rest, and hirelings
    /// hired before jobs, who behave as before.
    #[serde(default)]
    pub job: Option<Job>,
}

impl Companion {
    /// A pet just bought or tamed: following, no tricks, no pay.
    pub fn pet(id: Id, owner: CharacterId, name: String) -> Self {
        Self::new(
            id,
            owner,
            CompanionKind::Pet,
            name,
            Pay::default(),
            Morale::new(100),
        )
    }

    /// A hireling just hired on this pay.
    pub fn hireling(id: Id, owner: CharacterId, name: String, pay: Pay) -> Self {
        Self::new(
            id,
            owner,
            CompanionKind::Hireling,
            name,
            pay,
            Morale::default(),
        )
    }

    /// An escort quest's escortee joining: no wage, the quest pays.
    pub fn escort(id: Id, owner: CharacterId, name: String) -> Self {
        let pay = Pay::default();
        Self::new(
            id,
            owner,
            CompanionKind::Escort,
            name,
            pay,
            Morale::default(),
        )
    }

    fn new(
        id: Id,
        owner: CharacterId,
        kind: CompanionKind,
        name: String,
        pay: Pay,
        morale: Morale,
    ) -> Self {
        Self {
            id,
            owner,
            kind,
            name,
            stance: Stance::default(),
            tricks: Vec::new(),
            script: None,
            toggles: Toggles::default(),
            pay,
            morale,
            trick: None,
            training: Vec::new(),
            worked: 0,
            owed_share: 0,
            gifts_left: 0,
            job: None,
        }
    }

    /// The script it starts on, unless its owner chose one: its job's.
    pub fn default_script(&self) -> Option<Script> {
        self.script.or(self.job.map(Job::script))
    }

    /// Whether it has been trained in this trick.
    pub fn knows(&self, trick: Trick) -> bool {
        self.tricks.contains(&trick)
    }

    /// A pet learns a trick (kept in order, each once); people learn none.
    /// Whether it is new.
    pub fn learn(&mut self, trick: Trick) -> bool {
        if self.kind != CompanionKind::Pet || self.knows(trick) {
            return false;
        }
        self.tricks.push(trick);
        self.tricks.sort();
        true
    }
}
