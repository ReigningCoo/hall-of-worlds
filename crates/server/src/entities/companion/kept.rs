//! A companion kept up each tick by `crate::companions`: told its name,
//! stance and side, and who its owner last went for; and companions whose
//! owner has gone from the world taken away.

use std::collections::BTreeSet;

use shared::companion::{Script, Stance, Toggles, Trick};
use shared::facing::Heading;
use shared::id::Id;
use shared::livestock::Stage;

use super::super::{Mob, cells_apart};
use super::Scouting;
use crate::ServerWorld;
use crate::storage::SiteId;

/// How long after its owner last harmed someone a companion counts them as
/// who its owner goes for, in action ticks (10 s, Claude).
const ASSIST_TICKS: u64 = 200;
/// How recently its owner must have harmed someone to count as fighting
/// when it is knocked out, in action ticks (5 s, Claude).
const FIGHTING_TICKS: u64 = 100;

/// What a companion is told of its owner each tick.
pub(crate) struct Orders<'a> {
    pub(crate) owner_name: &'a str,
    pub(crate) name: &'a str,
    pub(crate) stance: Stance,
    /// Its side: the owner, their group mates and all their companions.
    pub(crate) side: &'a [Id],
    /// Kept at The Way Inn, staying on this cell by its bed or basket and
    /// seen by its owner alone (PR 5), whatever its stance.
    pub(crate) kept: Option<(i64, i64)>,
    /// The trick it was told to do (PR 9): none while kept.
    pub(crate) trick: Option<Trick>,
    /// Where its owner stands on its level and the way they face: a scout
    /// sets off from them that way.
    pub(crate) owner_at: Option<(i64, i64)>,
    pub(crate) facing: Heading,
    /// A hireling's morale (PR 11), moving its courage; `None` for the rest.
    pub(crate) morale: Option<u8>,
    /// A hireling's script as its owner chose it (`None`: the one that
    /// suits it) and its toggles (PR 12).
    pub(crate) script: Option<Script>,
    pub(crate) toggles: Toggles,
    /// A pet's stage of life (`grown.rs`); `None` for the rest.
    pub(crate) stage: Option<Stage>,
}

impl ServerWorld {
    /// Gives companion `id`, on level `place`, its `orders`, and whom its
    /// owner went for last (the nearest). Whether it lies knocked out; `None`
    /// if it isn't there.
    pub(crate) fn order_companion(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        orders: &Orders,
        tick: u64,
    ) -> Option<bool> {
        let population = self.populations.0.get_mut(&place)?;
        let index = population.mobs.iter().position(|mob| mob.id == id)?;
        let (owner, at) = {
            let mob = &population.mobs[index];
            (mob.companion()?.owner, mob.position)
        };
        let since = tick.saturating_sub(ASSIST_TICKS);
        let went_for =
            |mob: &&Mob| !orders.side.contains(&mob.id) && mob.harmed_by.harmed_since(owner, since);
        let assist = (population.mobs.iter().filter(went_for))
            .min_by_key(|mob| cells_apart(mob.position, at))
            .map(|mob| mob.id);
        let lately = tick.saturating_sub(FIGHTING_TICKS);
        let owner_fighting =
            (population.mobs.iter()).any(|mob| mob.harmed_by.harmed_since(owner, lately));
        let mob = &mut population.mobs[index];
        mob.seen_by = orders.kept.map(|_| owner);
        let position = mob.position;
        let tie = mob.companion.as_mut()?;
        if tie.kept != orders.kept.is_some() {
            // Called back, it takes up its own stance afresh.
            tie.kept = orders.kept.is_some();
            tie.stay = None;
        }
        let stance = match orders.kept {
            Some(_) => Stance::Stay,
            None => orders.stance,
        };
        if tie.name != orders.name {
            tie.name = orders.name.to_owned();
        }
        if tie.owner_name != orders.owner_name {
            tie.owner_name = orders.owner_name.to_owned();
        }
        if tie.stance != stance {
            tie.stance = stance;
            tie.stay = None;
        }
        // Told to stay, it keeps to the cell it was on; kept, to its bed.
        if let Some(cell) = orders.kept {
            tie.stay = Some(cell);
        } else if tie.stance == Stance::Stay && tie.stay.is_none() {
            tie.stay = Some(position);
        }
        let trick = orders.trick.filter(|_| orders.kept.is_none());
        if tie.trick != trick {
            take_up(tie, (trick, orders), position, tick);
        }
        if trick == Some(Trick::GuardSpot) && tie.stay.is_none() {
            tie.stay = Some(position);
        }
        tie.side = orders.side.to_vec();
        tie.assist = assist;
        tie.owner_fighting = owner_fighting;
        tie.morale = orders.morale;
        tie.script = tie.kit.script_now(orders.script);
        tie.toggles = orders.toggles;
        tie.stage = orders.stage;
        Some(tie.out)
    }

    /// Takes away every companion not in `wanted`: its owner has gone from
    /// this world (logged out, or gone to another). It is made again from
    /// their save wherever they turn up.
    pub(crate) fn sweep_companions(&mut self, wanted: &BTreeSet<Id>) {
        for population in self.populations.0.values_mut() {
            let stray = |mob: &Mob| mob.companion.is_some() && !wanted.contains(&mob.id);
            let gone: Vec<Id> = (population.mobs.iter())
                .filter(|mob| stray(mob))
                .map(|mob| mob.id)
                .collect();
            if gone.is_empty() {
                continue;
            }
            population.mobs.retain(|mob| !gone.contains(&mob.id));
            population.due.retain(|(_, id)| !gone.contains(id));
        }
    }
}

/// A companion takes up `trick` in place of the one it did: a scout sets off
/// from its owner the way they face; guarding keeps to where it is now;
/// leaving a guarded spot it follows again unless told to stay.
fn take_up(
    tie: &mut super::Tie,
    (trick, orders): (Option<Trick>, &Orders),
    position: (i64, i64),
    tick: u64,
) {
    if tie.trick == Some(Trick::GuardSpot) && tie.stance != Stance::Stay {
        tie.stay = None;
    }
    tie.trick = trick;
    tie.tricks.scout = None;
    tie.tricks.smelled.clear();
    match trick {
        Some(Trick::Scout) => {
            let from = orders.owner_at.unwrap_or(position);
            tie.tricks.scout = Some(Scouting::from(from, orders.facing, tick));
        }
        Some(Trick::GuardSpot) => tie.stay = Some(position),
        _ => {}
    }
}
