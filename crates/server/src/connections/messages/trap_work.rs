//! What the traps' work outside `connections` asks of a client (traps plan
//! PR 6: `sites/traps/disarm.rs`, `set.rs`): whether a wind-up is under
//! way, their attributes with every bonus, and practice of one skill.

use shared::sheet::Attributes;
use shared::skill::SkillId;

use crate::connections::Client;

impl Client {
    /// Whether an ability of theirs is winding up.
    pub(crate) fn is_winding_up(&self) -> bool {
        self.fight.pending.is_some()
    }

    /// Their attributes with every bonus (`bonuses.rs`).
    pub(crate) fn attributes_now(&self) -> &Attributes {
        &self.bonused.attributes
    }

    /// Practises `skill` by up to `amount` at action tick `tick` (one window
    /// a skill, `combat::Learning`), keeping and sending the sheet.
    pub(crate) fn practise_skill(&mut self, skill: SkillId, amount: u32, tick: u64) {
        let amount = self.learning.skills.take(skill, amount, tick);
        self.sheet.skills.practise(skill, amount);
        self.sheet.skills.used(skill, self.activity.played);
        self.unsaved = true;
        self.send_sheet(tick);
    }
}
