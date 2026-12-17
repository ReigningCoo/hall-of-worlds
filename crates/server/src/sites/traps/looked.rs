//! Looking about for traps, once a second with secret doors (traps plan
//! PR 5, `connections/messages/searching.rs`): each hidden trap in a cell
//! within touching distance that the player doesn't know of may be found,
//! likelier while searching (`trap::find_per_mille`, Search's roll). Search
//! only says "trap here": it is found, its kind not known. Detect Traps (PR 6)
//! looks at twice searching's chance, at traps found but not yet named too,
//! and names each with its safety. Detect Traps near a puzzle's part (trap
//! puzzles plan PR 3) finds the trap it works the same way, wherever that
//! is, rolled at the part's cell.

use shared::search::DOOR_REACH;
use shared::trap::{Look, find_per_mille, finds_trap};

use super::traps_on;
use crate::ServerWorld;
use crate::connections::Client;

impl Client {
    /// Rolls for each unknown trap in reach in `second` on map `map`, by
    /// `look` and their Perception and Observation, learning those found.
    /// Whether any was found.
    pub(crate) fn look_for_traps(
        &mut self,
        world: &mut ServerWorld,
        (second, map): (u64, u32),
        look: Look,
        (perception, observation): (u16, u32),
    ) -> bool {
        let Some(visit) = &self.visit else {
            return false;
        };
        let near = (self.entity_id(), visit.position());
        self.look_for_traps_near(world, (second, map), look, (perception, observation), near)
    }

    /// As `look_for_traps`, rolled by `roller` (`trap::finds_trap`) round cell
    /// `(px, py)` of the player's level: a pet sniffing about there
    /// (companions plan PR 9) finds them for its owner.
    pub(crate) fn look_for_traps_near(
        &mut self,
        world: &mut ServerWorld,
        (second, map): (u64, u32),
        look: Look,
        (perception, observation): (u16, u32),
        (roller, (px, py)): (shared::id::Id, (i64, i64)),
    ) -> bool {
        let Some(visit) = &self.visit else {
            return false;
        };
        let mut in_reach = Vec::new();
        for place in visit.trap_places() {
            for trap in traps_on(world, place)
                .iter()
                .filter(|t| t.hidden || look == Look::Detecting)
            {
                let near = (visit.visit_cell(place, trap.at.cell()))
                    .is_some_and(|(x, y)| (x - px).abs().max((y - py).abs()) <= DOOR_REACH);
                let unknown = match look {
                    Look::Detecting => !self.knows_all_of(place, trap),
                    _ => !self.knows_trap(place, trap),
                };
                if near && unknown {
                    in_reach.push((place, trap.clone(), trap.at.cell()));
                }
            }
            if look == Look::Detecting {
                for here in super::parts::parts_on(world, place) {
                    let near = (visit.visit_cell(place, here.part.at.cell))
                        .is_some_and(|(x, y)| (x - px).abs().max((y - py).abs()) <= DOOR_REACH);
                    if near && !self.knows_all_of(here.place, &here.trap) {
                        in_reach.push((here.place, here.trap, here.part.at.cell));
                    }
                }
            }
        }
        let mut found = false;
        for (place, trap, cell) in in_reach {
            let chance = find_per_mille(look, perception, observation, trap.difficulty());
            if finds_trap(roller, map, cell, second, chance) {
                found |= match look {
                    Look::Detecting => self.detect_trap(place, &trap),
                    _ => self.learn_trap(place, &trap, false),
                };
            }
        }
        found
    }
}
