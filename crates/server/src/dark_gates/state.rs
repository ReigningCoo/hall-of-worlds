//! A player's own part in the endgame: what is saved of it, and what their
//! client has been told of the gates near them.

use shared::hall::{GateCode, RUNES};
use shared::protocol::{BrokenGate, ChosenGate, GateNews, ServerMessage};
use shared::rune::{KnownRunes, teach};
use shared::skill::SkillId;

use crate::connections::Client;
use crate::storage::EndgameSave;

/// A client's endgame.
#[derive(Default)]
pub(crate) struct Endgame {
    pub(crate) saved: EndgameSave,
    /// The broken gates near them as last told (`None`: not yet), on which of
    /// the maps they have been on, and the tick to look again at.
    pub(super) told: Option<Vec<BrokenGate>>,
    pub(super) told_on: u32,
    pub(crate) look_at: u64,
    /// What they were last told their Astrolabe is set to.
    pub(super) told_astrolabe: Option<ChosenGate>,
    /// Runes that are no gate's, put on it at its panel (`choosing.rs`) in
    /// place of the gate saved: never saved, so whatever ends them puts that
    /// back.
    pub(super) nowhere: Option<GateCode>,
    /// The dark gate they stand in, told that it is.
    pub(super) refused_by: Option<u32>,
    /// Whether they were last told that dark gates work for them.
    told_past: bool,
}

impl Endgame {
    pub fn loaded(saved: EndgameSave) -> Self {
        Self {
            saved,
            ..Self::default()
        }
    }
}

impl Client {
    /// The runes the character knows, by their skills.
    pub(crate) fn known_runes(&self) -> KnownRunes {
        KnownRunes::of(&self.sheet.skills)
    }

    /// Tells the client the runes its character knows and whether they have
    /// won, on joining a world, when it forgets the gates near it too.
    pub(crate) fn send_endgame(&mut self) -> bool {
        self.endgame.told = None;
        self.endgame.told_astrolabe = None;
        self.endgame.nowhere = None;
        self.endgame.look_at = 0;
        self.tell_own(None)
    }

    /// The same whenever it changes: `learnt` is a rune just learnt.
    pub(super) fn tell_own(&mut self, learnt: Option<u8>) -> bool {
        let (won, runes) = (self.endgame.saved.won, self.known_runes());
        let past = self.past_dark_gates();
        self.endgame.told_past = past;
        self.link.send(&ServerMessage::Gates(GateNews::Own {
            runes,
            won,
            past,
            learnt,
        }))
    }

    /// Tells them again if their group has changed whether dark gates work for
    /// them.
    pub(super) fn tell_if_held_back(&mut self) {
        if self.endgame.told_past != self.past_dark_gates() {
            self.tell_own(None);
        }
    }

    /// Whether dark gates work for the player: they have won, and so has
    /// everyone in their group, online or not (owner).
    pub(crate) fn past_dark_gates(&self) -> bool {
        self.endgame.saved.won && !self.held_back()
    }

    /// Developer tools: the character knows every rune, or none, and any
    /// recovering gate may teach them again.
    pub(crate) fn know_runes(&mut self, all: bool, now: u64) -> bool {
        self.endgame.saved.learnt.clear();
        let skills = &mut self.sheet.skills;
        if all {
            (0..RUNES.len() as u8).for_each(|rune| teach(skills, rune));
        } else if let Some(runes) = SkillId::find("runes") {
            skills.forget(runes);
        }
        self.unsaved = true;
        self.send_sheet(now) && self.tell_own(None)
    }

    /// Developer tools: whether the character has won.
    pub(crate) fn set_won(&mut self, won: bool) -> bool {
        self.endgame.saved.won = won;
        // The gates near may let them through now, or no longer.
        self.endgame.look_at = 0;
        self.unsaved = true;
        self.tell_own(None)
    }
}
