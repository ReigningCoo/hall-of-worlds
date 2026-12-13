//! Hive minds: a hive's worth is the hive's. Its members (a `Family`, each
//! with a caste) share one record, thought once a tick for the whole hive
//! (`think_hives`), where the colony decides its goal (`colony`); each member
//! then makes its own cheap choice by its orders, with the record among its
//! inputs. Giant ants live in hives (`shared::mob::hive_spawns`); both brains
//! (the colony's and its members') were trained in plan PR 14.

use std::collections::{BTreeMap, BTreeSet};

use shared::behaviour::{Behaviours, Caste, Defence, Family, HiveWeights};
use shared::dungeon::Level;
use shared::id::Id;

use super::super::colony::{Orders, decide};
use super::super::think::Wake;
use super::super::{Mob, Spot, cells_apart};
use super::Brains;

/// An alarm scent lasts this many ticks.
pub(crate) const ALARM_TICKS: u64 = 100;
/// Members within this many cells count as nearby.
pub(crate) const NEAR: i64 = 10;

/// A mob that belongs to a hive: its family, caste and breed, as spawned.
pub(crate) type HiveMember = shared::mob::InHive;

/// What a hive knows of itself, shared by every member on the level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct HiveRecord {
    /// Where each member stands.
    pub members: Vec<(i64, i64)>,
    /// Whether a queen lives here.
    pub queen: bool,
    /// Where an alarm scent was laid, and when.
    pub alarm: Option<((i64, i64), u64)>,
    /// Where its queen lives (her home), while she lives.
    pub queen_at: Option<(i64, i64)>,
    /// Its breed's weights and defence (`Breed`).
    pub breed: Option<(HiveWeights, Defence)>,
    /// Where its scouts last ranged to, for workers to forage along.
    pub trail: Option<(i64, i64)>,
    /// What the colony decided this tick (`colony::decide`).
    pub orders: Option<Orders>,
}

impl HiveRecord {
    /// Members within `NEAR` of `at`, itself too.
    pub(crate) fn near(&self, at: (i64, i64)) -> usize {
        (self.members.iter())
            .filter(|&&one| cells_apart(one, at) <= NEAR)
            .count()
    }
}

/// Every hive on a level, by family. Never saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hives(pub BTreeMap<Family, HiveRecord>);

impl Hives {
    /// The record of the hive `mob` belongs to, if it does.
    pub(crate) fn of(&self, mob: &Mob) -> Option<&HiveRecord> {
        self.0.get(&mob.hive?.family)
    }
}

/// The hive-level think: each hive's record made again from its members, an
/// alarm laid where a member was harmed or heard one, then the colony decides
/// (`colony::decide`): its goal, its members' orders, recruits near a fresh
/// alarm (by its breed's recruitment) and errands for those at rest, who are
/// put in `due`. Costs nothing on levels with no hive.
pub(crate) fn think_hives(
    mobs: &mut [Mob],
    hives: &mut Hives,
    due: &mut BTreeSet<(u64, Id)>,
    (level, creatures, behaviours, brains): (&Level, &[Spot], &Behaviours, &Brains),
    tick: u64,
) {
    if hives.0.is_empty() && mobs.iter().all(|mob| mob.hive.is_none()) {
        return;
    }
    let mut fresh = BTreeMap::new();
    for record in hives.0.values_mut() {
        record.members.clear();
        record.queen = false;
        record.queen_at = None;
        record.alarm = record.alarm.filter(|&(_, at)| tick < at + ALARM_TICKS);
    }
    for mob in mobs.iter() {
        let Some(member) = mob.hive else { continue };
        let record = hives.0.entry(member.family).or_default();
        record.members.push(mob.position);
        if member.caste == Caste::Queen {
            record.queen = true;
            record.queen_at = Some(mob.home);
        }
        let breed = behaviours
            .of(mob.kind)
            .breeds
            .get(usize::from(member.breed));
        record.breed = breed.map(|breed| (breed.weights, breed.defence));
        if matches!(mob.think.woken(), Some(Wake::Harmed | Wake::Alarm)) && record.alarm.is_none() {
            record.alarm = Some((mob.position, tick));
            fresh.insert(member.family, mob.position);
        }
    }
    hives.0.retain(|_, record| !record.members.is_empty());
    let net = brains.colony.as_ref();
    decide(
        mobs,
        hives,
        (level, creatures, net),
        (&mut fresh, due),
        tick,
    );
}
