//! Who has harmed a mob, and when last, so a kill goes to everyone who helped
//! (owner, 2026-11-07). Kept in memory only, and forgotten once the mob gives up
//! fighting (`Doing::gave_up`).

use shared::alignment::{Alignment, Deed};
use shared::creature::CreatureKind;
use shared::id::Id;

use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// How long after their last blow someone still shares in a kill: 2 minutes, in
/// action ticks (20 a second). Long enough to have been part of it, short enough
/// that leaving and letting another finish it off doesn't count.
pub(crate) const KILL_CREDIT_TICKS: u64 = 2 * 60 * 20;

/// Each who harmed a mob, and the action tick they last did.
#[derive(Clone, Debug, Default)]
pub(crate) struct HarmedBy(Vec<(Id, u64)>);

impl HarmedBy {
    /// They harmed it at `now`, and anyone whose blows are too old is forgotten.
    pub fn harmed(&mut self, who: Id, now: u64) {
        self.0
            .retain(|&(id, at)| id != who && at + KILL_CREDIT_TICKS > now);
        self.0.push((who, now));
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Whether `who` harmed it at `since` or later.
    pub fn harmed_since(&self, who: Id, since: u64) -> bool {
        self.0.iter().any(|&(id, at)| id == who && at >= since)
    }

    /// Who shares in its death at `now`: everyone who harmed it recently enough.
    pub fn credited(&self, now: u64) -> impl Iterator<Item = Id> + '_ {
        self.0
            .iter()
            .filter(move |&&(_, at)| at + KILL_CREDIT_TICKS > now)
            .map(|&(id, _)| id)
    }
}

/// A mob killed, for the players who helped to be told (`credit_kills`).
pub(crate) struct Kill {
    /// The level it died on.
    pub place: (SiteId, u32),
    pub kind: CreatureKind,
    pub by: HarmedBy,
    /// Its alignment, if it had one (animals don't).
    pub alignment: Option<Alignment>,
    /// Those of `by` for whom it was self-defence (`Memory::provoked`).
    pub provoked: Vec<Id>,
    /// It was its site's quest boss.
    pub boss: bool,
    /// Hostile to strangers by its temper, its band's where that sets one
    /// (bandits): towns think better of its killers.
    pub hostile: bool,
    /// Someone escorted: their quester and quest, which fails.
    pub escort: Option<(Id, shared::quest::QuestId)>,
    /// The site whose save keeps it (its own site's for a site's mob about in
    /// the wilderness, as a bandit camp's are), and its band: a camp's
    /// bounty counts its own band's dead (`quests/camps.rs`).
    pub home: SiteId,
    pub band: shared::behaviour::Band,
    /// A dark gate's guard, which counts for no quest nor any town.
    pub guard: bool,
}

impl Kill {
    /// What it was for this one of its killers, if it moves their alignment.
    fn deed_for(&self, who: Id) -> Option<Deed> {
        Some(Deed::Killed {
            victim: self.alignment?,
            provoked: self.provoked.contains(&who),
        })
    }
}

/// Every tick, after telling who died: each kill counts, in `Sheet::foes`, for
/// everyone who harmed the mob in the last `KILL_CREDIT_TICKS` and is still on
/// its level (so not if they were killed, or left), and moves their alignment
/// (`Deed::Killed`): down for a Neutral or Good victim, unless in self-defence.
pub(super) fn credit_kills(clients: &mut [Client], world: &mut ServerWorld) {
    let now = world.action_clock.ticks();
    for kill in std::mem::take(&mut world.kills) {
        if let Some(escort) = kill.escort {
            crate::quests::escortee_killed(clients, world, escort);
        }
        let mut credited = Vec::new();
        for who in kill.by.credited(now) {
            let Some(client) = clients.iter_mut().find(|c| c.entity_id() == who) else {
                continue;
            };
            let here = client.visit.as_ref().map(|visit| visit.population());
            if here == Some(kill.place) {
                client.sheet.foes.defeated(kill.kind);
                credited.push(who);
                // Killing someone escorted counts for no quest.
                if kill.escort.is_none() && !kill.guard {
                    crate::quests::killed(client, world, &kill);
                }
                if let (Some(deed), Some(alignment)) =
                    (kill.deed_for(who), client.sheet.alignment.as_mut())
                {
                    *alignment = alignment.after(deed);
                }
                client.unsaved = true;
            }
        }
        // In a quest's dungeon it counts for their group mates there too.
        if kill.escort.is_none() && !kill.guard {
            crate::quests::credit_mates(clients, world, kill.place, kill.kind, &credited);
        }
    }
}

/// For tests: a mob on the client's level dies by their hand, and it counts.
#[cfg(test)]
pub(crate) fn killed_by(client: &mut Client, world: &mut ServerWorld, mob: Id) {
    let place = client.visit.as_ref().expect("on a level").population();
    let now = world.action_clock.ticks();
    let population = world.populations.0.get_mut(&place).expect("in use");
    let one = population.mobs.iter_mut().find(|one| one.id == mob);
    one.expect("about")
        .harmed_by
        .harmed(client.entity_id(), now);
    super::gear::bury(world, place, place.1, mob, true);
    credit_kills(std::slice::from_mut(client), world);
}

#[cfg(test)]
mod tests;
