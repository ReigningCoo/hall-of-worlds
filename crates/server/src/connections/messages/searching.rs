//! Looking about, once a second (hidden pois plan PR 3): on a level, each
//! secret door and hidden trap (traps plan PR 5, `sites::traps`'s
//! `looked.rs`: "trap here") within touching distance not yet known may be
//! found, likelier while searching (`Ability::Search`); with Detect Traps on
//! (traps plan PR 6), traps alone at twice searching's chance, named with
//! their safeties; on the world map, searching finds hidden pois further
//! off, standing still too. A second spent searching or detecting practises
//! Observation a little.

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::facing::observation_skill;
use shared::search::{SEARCH_PRACTICE, SEARCH_REACH_SQUARED, door_chance_per_mille, finds_door};
use shared::trap::Look;

use crate::connections::Client;
use crate::{ServerWorld, sites};

impl Client {
    /// Looks about in each new whole second of action ticks to `now` (only
    /// the latest, after a pause). `false` if the client has gone.
    pub(crate) fn keep_search(&mut self, world: &mut ServerWorld, now: u64) -> bool {
        let second = now / ACTION_TICKS_PER_SECOND as u64;
        if second <= self.learning.sneak.searched_to {
            return true;
        }
        self.learning.sneak.searched_to = second;
        let searching = self.searching();
        let detecting = self.detecting_traps();
        if searching || detecting {
            self.practise_searching(now);
        }
        match (&self.visit, self.character.hall) {
            (Some(_), _) => {
                self.look_for_doors(second, searching);
                let look = match (detecting, searching) {
                    (true, _) => Look::Detecting,
                    (false, true) => Look::Searching,
                    (false, false) => Look::Passing,
                };
                let senses = (self.bonused.attributes.perception, self.observation());
                self.look_for_traps(world, (second, self.map), look, senses);
                true
            }
            (None, None) if searching => sites::found_on_map(self, world, SEARCH_REACH_SQUARED),
            _ => true,
        }
    }

    /// Rolls for each secret door in reach not yet known (`search::finds_door`),
    /// remembering and showing those found.
    fn look_for_doors(&mut self, second: u64, searching: bool) {
        let Some(character) = self.character_id else {
            return;
        };
        let unfound = sites::unfound_secret_doors(self);
        if unfound.is_empty() {
            return;
        }
        let perception = self.bonused.attributes.perception;
        let observation = self.observation();
        let chance = door_chance_per_mille(searching, perception, observation);
        let found: Vec<_> = (unfound.into_iter())
            .filter(|&door| finds_door(character.0, self.map, door, second, chance))
            .collect();
        if !found.is_empty() {
            sites::learn_secret_doors(self, &found);
        }
    }

    /// The map they are on, which searching's rolls go by (a pet sniffing
    /// for them too, companions plan PR 9).
    pub(crate) fn map_number(&self) -> u32 {
        self.map
    }

    /// Their Observation now.
    fn observation(&self) -> u32 {
        self.sheet.skills.value(observation_skill())
    }

    /// A second spent searching practises Observation (at most a lot every
    /// 5 seconds, as all practice).
    fn practise_searching(&mut self, now: u64) {
        let skill = observation_skill();
        let amount = self.learning.skills.take(skill, SEARCH_PRACTICE, now);
        if amount > 0 {
            self.sheet.skills.practise(skill, amount);
            self.sheet.skills.used(skill, self.activity.played);
            self.unsaved = true;
        }
    }
}

#[cfg(test)]
mod tests;
