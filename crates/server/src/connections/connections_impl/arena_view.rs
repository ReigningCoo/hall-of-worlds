//! What the arena (`crate::arena`, mob combat abilities plan PR 10) sees of
//! the players it plays (its bots) and gives them: kit and skills put
//! straight into their characters, as the server's own tests do.

use shared::id::Id;
use shared::item::{Item, StackLimits};
use shared::skill::{SkillId, practice_for};

use super::super::{Client, Connections};
use crate::arena::BotView;
use crate::ids::new_id;

impl Connections {
    /// Everyone connected: the arena's bots.
    pub(crate) fn arena_clients(&self) -> &[Client] {
        &self.clients
    }

    /// Everyone connected, to kit out.
    pub(crate) fn arena_clients_mut(&mut self) -> &mut [Client] {
        &mut self.clients
    }
}

impl Client {
    /// How it is at tick `now`.
    pub(crate) fn arena_view(&self, now: u64) -> BotView {
        let (health, mana) = self.told_vitals(now);
        let per_mille = |told: shared::vitals::VitalNow| {
            (u64::from(told.value.0) / u64::from(told.most.max(1))).min(1000) as u16
        };
        BotView {
            id: self
                .character_id
                .map_or(Id::NOBODY, |character| character.0),
            on: (self.visit.as_ref())
                .filter(|_| self.fight.died.is_none())
                .map(|visit| (visit.population(), visit.position())),
            health: per_mille(health),
            mana: per_mille(mana),
            busy: !self.waiting.is_empty() || self.fight.pending.is_some(),
            map: self.map,
        }
    }

    /// Gives it `items`, holds those in `held`, and raises each of `skills`
    /// to its percent: told to its client as any change is.
    pub(crate) fn arm(&mut self, items: Vec<Item>, held: &[Id], skills: &[(SkillId, u32)]) {
        for item in items {
            // Kit that doesn't fit is left out: the arena gives little.
            let _ = (self.inventory).give(item, StackLimits::NONE, &mut new_id);
        }
        for &id in held {
            let _ = self.inventory.wear(id);
        }
        for &(skill, percent) in skills {
            self.sheet.skills.practise(skill, practice_for(percent));
        }
        self.speed = self.sheet.speed(&self.inventory);
        self.send_inventory();
    }
}
