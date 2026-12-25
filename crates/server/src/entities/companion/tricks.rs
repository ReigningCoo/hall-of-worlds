//! A pet doing a trick it was trained in (companions plan PR 9): what it
//! keeps meanwhile (`TrickState`), and what it brings or tells its owner
//! once beside them again (`ServerWorld::companion_tricks`): Fetch coins'
//! coins (picked up through desire, `desire/fetch.rs`), Scout's report of
//! who it saw out there. Search's sniffing is `sniff.rs`; Guard spot is
//! `foes.rs` and `feeling.rs` keeping to the spot it was on.

use shared::companion::{Compass, Trick, TrickReport};
use shared::creature::CreatureKind;
use shared::dungeon::line_is_clear;
use shared::facing::{Heading, UNIT};
use shared::id::Id;
use shared::item::Item;

use super::super::{Mob, cells_apart};
use super::follow::FOLLOW_GAP;
use crate::ServerWorld;
use crate::storage::SiteId;

/// How far ahead a scout goes, in cells (Claude).
pub(crate) const SCOUT_REACH: i64 = 15;
/// How long a scout is out at most before coming back, in action ticks
/// (Claude: 30 s).
pub(super) const SCOUT_TICKS: u64 = 30 * 20;
/// How far from the spot it guards a pet goes for those coming near, in
/// cells (Claude).
pub(crate) const GUARD_REACH: i64 = 4;

/// What a pet keeps while doing its trick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TrickState {
    /// Scout: out or on its way back.
    pub(crate) scout: Option<Scouting>,
    /// Fetch coins: coins picked up, to be brought to its owner.
    pub(crate) fetched: Vec<Item>,
    /// Search: creatures it has smelled already, told once each.
    pub(crate) smelled: Vec<Id>,
}

/// A scout's way out and what it saw there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scouting {
    pub(crate) goal: (i64, i64),
    pub(crate) since: u64,
    /// Turned for home: following its owner again.
    pub(crate) back: bool,
    pub(crate) way: Option<Compass>,
    /// Everyone not on its side it saw, once each.
    pub(crate) seen: Vec<(Id, CreatureKind)>,
}

impl Scouting {
    /// Setting out from `at`, `SCOUT_REACH` cells the way its owner faces.
    pub(crate) fn from(at: (i64, i64), facing: Heading, tick: u64) -> Self {
        let (ux, uy) = facing.unit();
        let goal = (
            at.0 + ux * SCOUT_REACH / UNIT,
            at.1 + uy * SCOUT_REACH / UNIT,
        );
        Self {
            goal,
            since: tick,
            back: false,
            way: Compass::of(goal.0 - at.0, goal.1 - at.1),
            seen: Vec::new(),
        }
    }

    /// Whether it should turn for home: there, out too long, or stopped
    /// short (`stopped`: it gave up the way).
    pub(super) fn done_out(&self, at: (i64, i64), stopped: bool, tick: u64) -> bool {
        cells_apart(at, self.goal) <= 1 || tick.saturating_sub(self.since) > SCOUT_TICKS || stopped
    }

    /// What it tells: who it saw, by kind, the most first.
    pub(crate) fn report(&self) -> TrickReport {
        let mut seen: Vec<(CreatureKind, u16)> = Vec::new();
        for (_, kind) in &self.seen {
            match seen.iter_mut().find(|(one, _)| one == kind) {
                Some((_, count)) => *count += 1,
                None => seen.push((*kind, 1)),
            }
        }
        seen.sort_by_key(|(kind, count)| (std::cmp::Reverse(*count), *kind));
        TrickReport::Scouted {
            way: self.way,
            seen,
        }
    }
}

/// What a pet brings or tells its owner this tick.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct TrickNews {
    /// Coins fetched, now handed over.
    pub(crate) fetched: Vec<Item>,
    /// Back from scouting: its report (Scout is then done).
    pub(crate) scouted: Option<TrickReport>,
}

impl Mob {
    /// The coins it had fetched and not yet handed over, taken from it.
    pub(crate) fn take_fetched(&mut self) -> Vec<Item> {
        let tie = self.companion.as_mut();
        tie.map_or_else(Vec::new, |tie| std::mem::take(&mut tie.tricks.fetched))
    }
}

impl ServerWorld {
    /// Coins companion `id` had fetched and not yet handed over, taken from
    /// it on whatever level it is.
    pub(crate) fn take_fetched(&mut self, id: Id) -> Vec<Item> {
        let mut mobs = (self.populations.0.values_mut()).flat_map(|p| &mut p.mobs);
        mobs.find(|mob| mob.id == id)
            .map_or_else(Vec::new, Mob::take_fetched)
    }

    /// Coins companion `id` on level `place` couldn't hand over, kept until
    /// it can.
    pub(crate) fn keep_fetched(&mut self, place: (SiteId, u32), id: Id, coins: Vec<Item>) {
        if let Some(tie) =
            (self.companion_mob_mut(place, id)).and_then(|mob| mob.companion.as_mut())
        {
            tie.tricks.fetched.extend(coins);
        }
    }

    /// Companion `id` on level `place` does its trick a tick: a scout out
    /// notes who it sees; beside its owner (at `owner`), coins fetched are
    /// handed over and a scout back tells what it saw.
    pub(crate) fn companion_tricks(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        owner: Option<(i64, i64)>,
    ) -> TrickNews {
        let Some(population) = self.populations.0.get_mut(&place) else {
            return TrickNews::default();
        };
        let Some(index) = population.mobs.iter().position(|mob| mob.id == id) else {
            return TrickNews::default();
        };
        let seen = scout_sees(&population.mobs, index, &population.level);
        let mob = &mut population.mobs[index];
        let at = mob.position;
        let Some(tie) = mob.companion.as_mut() else {
            return TrickNews::default();
        };
        let beside = owner.is_some_and(|owner| cells_apart(owner, at) <= FOLLOW_GAP);
        let mut news = TrickNews::default();
        if let Some(scout) = tie.tricks.scout.as_mut() {
            for one in seen {
                if !scout.seen.iter().any(|(id, _)| *id == one.0) {
                    scout.seen.push(one);
                }
            }
            if scout.back && beside {
                news.scouted = Some(scout.report());
                tie.tricks.scout = None;
            }
        }
        if beside && !tie.tricks.fetched.is_empty() {
            news.fetched = std::mem::take(&mut tie.tricks.fetched);
        }
        news
    }
}

/// Whom the scout at `index` among `mobs` sees while out: everyone not on
/// its side and not a companion, within its sight with the way clear.
fn scout_sees(
    mobs: &[Mob],
    index: usize,
    level: &shared::dungeon::Level,
) -> Vec<(Id, CreatureKind)> {
    let me = &mobs[index];
    let Some(tie) = me.companion.as_ref() else {
        return Vec::new();
    };
    if !(tie.tricks.scout.as_ref()).is_some_and(|scout| !scout.back)
        || tie.trick != Some(Trick::Scout)
    {
        return Vec::new();
    }
    let sight = me.kind.senses().sight_range();
    (mobs.iter())
        .filter(|other| other.id != me.id && other.companion.is_none())
        .filter(|other| !tie.sides_with(other.id))
        .filter(|other| cells_apart(other.position, me.position) <= sight)
        .filter(|other| line_is_clear(level, me.position, other.position))
        .map(|other| (other.id, other.kind))
        .collect()
}
