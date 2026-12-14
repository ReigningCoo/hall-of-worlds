//! A bandit camp's bounty (Bestiary plan PR 5, owner): every town within
//! reach of a camp (`radius`) offers a quest to slay the camp's own band
//! (`Hook::Band`: the camp's bandits, not its hedge mages or the ambushers on
//! the roads round it), paid from all their purses: a share a bandit times
//! the towns offering it, well above any slay quest. The server clears the
//! camp once its band is all dead: its bounty is offered no more anywhere,
//! and it raids no more.

use super::artifact_line::giver;
use super::givers::quest_seed;
use super::make::{Making, make};
use super::plan::Plan;
use super::world::{MOST_RADIUS, pois_within, radius, within};
use super::{Hook, Quest, QuestId, QuestKind, QuestWorld, Slot, Step, Target, givers};
use crate::creature::CreatureKind;
use crate::mob::camp_bandits;
use crate::poi::{Poi, PoiKind, PoiMap};
use crate::rng::Seed;
use crate::site::BuildingLook;
use crate::story::Goal;

/// Copper each town puts up for each of a camp's bandits (Claude's first
/// guess, *to balance*): a camp of 7 near two towns pays 3,500, where an
/// ordinary slay quest pays about 300 (at most about 1,000).
pub const BOUNTY_A_BANDIT: u64 = 250;

/// Every town offering the bounty on `camp` (those it is within reach of),
/// by chunk.
pub fn bounty_towns(pois: &PoiMap, camp: &Poi) -> Vec<Poi> {
    (pois_within(pois, camp, MOST_RADIUS).into_iter())
        .filter(|town| town.kind.is_town() && within(pois, town, camp, radius(town.kind, false)))
        .collect()
}

/// What the bounty on `camp` pays, in copper, in each town offering it: a
/// share a bandit from every one of them, rounded up to 5.
pub fn bounty_pay(pois: &PoiMap, camp: &Poi) -> u64 {
    let bandits = camp_bandits(camp.seed).len() as u64;
    pooled(bandits, bounty_towns(pois, camp).len() as u64)
}

fn pooled(bandits: u64, towns: u64) -> u64 {
    (BOUNTY_A_BANDIT * bandits * towns).div_ceil(5) * 5
}

/// `town`'s bounties, one for each bandit camp within its reach, given by
/// one of its givers (by its seed), each a quest of its own needing nothing.
pub(super) fn camp_bounties(
    world: &QuestWorld,
    town: &Poi,
    buildings: &[BuildingLook],
) -> Vec<Quest> {
    let camps: Vec<Poi> = (pois_within(world.pois, town, radius(town.kind, false)).into_iter())
        .filter(|poi| poi.kind == PoiKind::BanditCamp)
        .collect();
    if camps.is_empty() {
        return Vec::new();
    }
    let seed = quest_seed(town).derive("bounty");
    let mut rng = seed.derive("giver").rng();
    let Some(building) = giver(town, buildings, &mut rng) else {
        return Vec::new();
    };
    // Past the slots and the artifact line's member.
    let member = (givers(town, buildings).iter())
        .find(|g| g.building == building)
        .map_or(0, |g| u32::from(g.slots) + 1);
    let mut quests = Vec::new();
    for camp in camps {
        let bandits = camp_bandits(camp.seed).len() as u64;
        if bandits == 0 {
            continue;
        }
        let at = [camp.chunk.x, camp.chunk.y];
        let towns = bounty_towns(world.pois, &camp).len() as u64;
        let plan = Plan {
            steps: vec![Step {
                goal: Goal::Slay,
                target: Target::Poi {
                    chunk: camp.chunk,
                    hook: Hook::Band,
                },
                count: Some(bandits as u32),
                after: Vec::new(),
                alternatives: Vec::new(),
                herb: None,
            }],
            place: Some(camp),
            creatures: Some((CreatureKind::Human, bandits as u32)),
            ..Plan::default()
        };
        let making = Making {
            id: QuestId {
                town: town.chunk,
                slot: Slot::Bounty { camp: camp.chunk },
            },
            kind: QuestKind::Normal,
            building,
            member,
            requirements: Vec::new(),
            chain: 0,
            parts: 1,
            earlier: None,
            dark: false,
            continues: false,
            text_seed: Seed::new(seed.derive("text").at(&at)),
            prize: None,
            pay: Some(pooled(bandits, towns)),
        };
        let mut rng = Seed::new(seed.derive("make").at(&at)).rng();
        quests.push(make(world, town, &plan, making, &mut rng));
    }
    quests
}

#[cfg(test)]
#[path = "bounty_tests.rs"]
mod tests;
