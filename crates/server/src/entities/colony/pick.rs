//! Picking a colony's goal (`Goal`), as one individual would: a dead queen
//! breaks it; someone within its breed's defence is turned on; a fresh alarm
//! brings it; otherwise its expansion drive, split by its breed's weights into
//! scouting, foraging and protecting, picks a new errand every `PLAN_TICKS`.

use shared::behaviour::{Family, HiveWeights};
use shared::id::Id;
use shared::rng::Seed;

use super::Goal;

/// How long a colony keeps to one expansion goal: a minute.
pub(crate) const PLAN_TICKS: u64 = 1200;
/// How far out scouts range, in cells.
pub(crate) const SCOUT_RANGE: i64 = 18;
/// How far out workers forage with no trail laid, in cells.
pub(crate) const FORAGE_RANGE: i64 = 10;

/// What a colony knows as it picks its goal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Colony {
    pub family: Family,
    /// Where its queen lives; `None` once she is dead.
    pub queen_at: Option<(i64, i64)>,
    pub weights: HiveWeights,
    /// Where a fresh alarm scent lies.
    pub alarm: Option<(i64, i64)>,
    /// Where its scouts last ranged to.
    pub trail: Option<(i64, i64)>,
    /// Someone within its defence, and where they stand.
    pub intruder: Option<(Id, (i64, i64))>,
}

/// The goal `colony` picks at `tick`.
pub(crate) fn pick_goal(colony: &Colony, tick: u64) -> Goal {
    let Some(queen) = colony.queen_at else {
        return Goal::Broken;
    };
    if let Some((against, at)) = colony.intruder {
        return Goal::Defend { against, at };
    }
    if let Some(at) = colony.alarm {
        return Goal::Alarm { at };
    }
    expansion(colony, queen, tick)
}

/// Scouting, foraging or protecting, rolled by their weights for this
/// stretch of `PLAN_TICKS`, the same for every tick of it.
fn expansion(colony: &Colony, queen: (i64, i64), tick: u64) -> Goal {
    let HiveWeights {
        scouting,
        foraging,
        protecting,
        ..
    } = colony.weights;
    let (scouting, foraging) = (u64::from(scouting), u64::from(foraging));
    let total = scouting + foraging + u64::from(protecting);
    if total == 0 {
        return Goal::Guard;
    }
    let plan = (tick / PLAN_TICKS) as i64;
    let seed = Seed::new(colony.family.0).derive("colony");
    let roll = seed.at(&[plan]) % total;
    let way = seed.at(&[plan, 1]);
    if roll < scouting {
        return Goal::Expand {
            toward: out_from(queen, way, SCOUT_RANGE),
        };
    }
    if roll < scouting + foraging {
        let at = (colony.trail).unwrap_or_else(|| out_from(queen, way, FORAGE_RANGE));
        return Goal::Forage { at };
    }
    Goal::Guard
}

/// A cell `range` out from `from` in one of the eight ways, by `roll`.
pub(crate) fn out_from(from: (i64, i64), roll: u64, range: i64) -> (i64, i64) {
    const WAYS: [(i64, i64); 8] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let (dx, dy) = WAYS[(roll % 8) as usize];
    (from.0 + dx * range, from.1 + dy * range)
}
