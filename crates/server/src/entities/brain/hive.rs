//! Hive minds: a hive's worth is the hive's. Its members (a `Family`, each
//! with a caste) share one record, thought once a tick for the whole hive
//! (`think_hives`); each member then makes its own cheap choice with the
//! record among its inputs. No hive creature exists yet (ants later): the
//! brain is built and left untrained.

use std::collections::BTreeMap;

use shared::behaviour::Family;

use super::super::think::Wake;
use super::super::{Mob, cells_apart};

/// An alarm scent lasts this many ticks.
pub(crate) const ALARM_TICKS: u64 = 100;
/// Members within this many cells of a fresh alarm are recruited (woken).
pub(crate) const RECRUIT: i64 = 12;
/// Members within this many cells count as nearby.
pub(crate) const NEAR: i64 = 10;

/// What a member does for its hive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Caste {
    Worker,
    Soldier,
    Scout,
    Queen,
}

/// A mob that belongs to a hive: none yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HiveMember {
    pub family: Family,
    pub caste: Caste,
}

/// What a hive knows of itself, shared by every member on the level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct HiveRecord {
    /// Where each member stands.
    pub members: Vec<(i64, i64)>,
    /// Whether a queen lives here.
    pub queen: bool,
    /// Where an alarm scent was laid, and when.
    pub alarm: Option<((i64, i64), u64)>,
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
/// alarm laid where a member was harmed or heard one, and members near a
/// fresh alarm woken to come (alarm scent recruits). Costs nothing on levels
/// with no hive.
pub(crate) fn think_hives(mobs: &mut [Mob], hives: &mut Hives, tick: u64) {
    if hives.0.is_empty() && mobs.iter().all(|mob| mob.hive.is_none()) {
        return;
    }
    let mut fresh = BTreeMap::new();
    for record in hives.0.values_mut() {
        record.members.clear();
        record.queen = false;
        record.alarm = record.alarm.filter(|&(_, at)| tick < at + ALARM_TICKS);
    }
    for mob in mobs.iter() {
        let Some(member) = mob.hive else { continue };
        let record = hives.0.entry(member.family).or_default();
        record.members.push(mob.position);
        record.queen |= member.caste == Caste::Queen;
        if matches!(mob.think.woken(), Some(Wake::Harmed | Wake::Alarm)) && record.alarm.is_none() {
            record.alarm = Some((mob.position, tick));
            fresh.insert(member.family, mob.position);
        }
    }
    hives.0.retain(|_, record| !record.members.is_empty());
    for mob in mobs.iter_mut() {
        let Some(member) = mob.hive else { continue };
        let near = fresh.get(&member.family);
        if near.is_some_and(|&at| cells_apart(at, mob.position) <= RECRUIT) {
            mob.think.wake(Wake::Alarm);
        }
    }
}
