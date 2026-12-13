//! The colony decides, once a tick for each hive, after its record is made
//! again (`brain::think_hives`): whom it turns on, where its scouts have got
//! to, its goal; then every member is told its orders, those near a fresh
//! alarm are recruited, and members at rest set about the goal.

use std::collections::{BTreeMap, BTreeSet};

use shared::behaviour::{Caste, Defence, Family, HiveWeights};
use shared::dungeon::Level;
use shared::id::Id;

use super::super::brain::{Hives, Net};
use super::super::{Doing, Mob, Spot};
use super::Orders;
use super::count::count;
use super::errand::{errand, recruited};
use super::intruder::intruder;
use super::judge::choose_goal;
use super::pick::Colony;

/// Where alarms were laid this tick, by family.
pub(in crate::entities) type Fresh = BTreeMap<Family, (i64, i64)>;

/// A hive whose breed isn't known (a server's mods took it away) still keeps
/// its nest and answers alarms.
const UNKNOWN_BREED: (HiveWeights, Defence) = (
    HiveWeights {
        scouting: 0,
        foraging: 0,
        protecting: 50,
        recruitment: 50,
    },
    Defence::Nest,
);

/// Each hive's goal and its members' orders; `fresh` holds where alarms were
/// laid this tick, by family, and gets any the colony lays itself. Members
/// set going are put in `due` to act. With a colony `net`, the goal is
/// weighed by it (`judge`).
pub(in crate::entities) fn decide(
    mobs: &mut [Mob],
    hives: &mut Hives,
    (level, creatures, net): (&Level, &[Spot], Option<&Net>),
    (fresh, due): (&mut Fresh, &mut BTreeSet<(u64, Id)>),
    tick: u64,
) {
    for (&family, record) in hives.0.iter_mut() {
        let (weights, defence) = record.breed.unwrap_or(UNKNOWN_BREED);
        let members: Vec<&Mob> = (mobs.iter())
            .filter(|mob| mob.hive.is_some_and(|member| member.family == family))
            .collect();
        // Where a scout stands looking, out on its errand, is the trail.
        let looking = members.iter().find_map(|mob| match mob.doing {
            Doing::Investigating {
                at,
                looking: Some(_),
                ..
            } if mob.hive.is_some_and(|member| member.caste == Caste::Scout) => Some(at),
            _ => None,
        });
        record.trail = looking.or(record.trail);
        let seen = (record.queen_at)
            .and_then(|queen| intruder(&members, creatures, level, (defence, queen)));
        // Turning on someone lays the alarm scent that recruits the rest.
        if let Some((_, at)) = seen
            && record.alarm.is_none()
        {
            record.alarm = Some((at, tick));
            fresh.insert(family, at);
        }
        let colony = Colony {
            family,
            queen_at: record.queen_at,
            weights,
            defence,
            alarm: record.alarm.map(|(at, _)| at),
            trail: record.trail,
            intruder: seen,
        };
        let counted = match net {
            Some(_) => count(&members, creatures, level, record.queen_at),
            None => Default::default(),
        };
        let last = record.orders.map(|orders| orders.goal);
        record.orders = Some(Orders {
            goal: choose_goal(&colony, &counted, (net, last), tick),
            weights,
            defence,
            queen_at: record.queen_at,
            alarm: colony.alarm,
        });
    }
    for mob in mobs.iter_mut() {
        let Some(member) = mob.hive else { continue };
        let Some(orders) = hives.0.get(&member.family).and_then(|record| record.orders) else {
            continue;
        };
        mob.think.orders = Some(orders);
        let alarm = fresh.get(&member.family).copied();
        let set_out = match alarm {
            Some(at) => recruited(mob, &orders, at, tick),
            None => false,
        } || errand(mob, &orders, tick);
        if set_out {
            due.insert((mob.energy.ready_at(tick, mob.speed), mob.id));
        }
    }
}

/// What Inspect says of a member's colony.
pub(in crate::entities) fn describe(mob: &Mob) -> Option<String> {
    let member = mob.hive?;
    let orders = mob.think.orders?;
    let queen = match orders.queen_at {
        Some(_) => "queen lives",
        None => "queen dead",
    };
    let goal = orders.goal.name();
    Some(format!("{:?} of a hive: {goal}, {queen}", member.caste))
}
