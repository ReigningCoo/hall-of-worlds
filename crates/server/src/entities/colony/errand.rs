//! Members at rest following their colony's goal: workers out to forage,
//! scouts ranging towards new ground (where they get to becomes the trail
//! workers forage along), members of a broken colony that scatters wandering
//! off, and an alarm recruiting those near enough by its breed's recruitment.

use shared::behaviour::Caste;
use shared::rng::Seed;

use super::super::{Doing, Mob, SETTLING_STEPS, cells_apart};
use super::{Goal, Orders};

/// The odds a tick that a member at rest sets out, per point of its breed's
/// weight for the errand, in this many: at foraging 70 each worker at rest
/// sets out after about 30 ticks, so a stream of them is out at once.
const ODDS: u64 = 2000;
/// How far round an errand's place each member makes for, in cells.
const SPREAD: i64 = 2;
/// The base reach of an alarm, in cells, scaled by recruitment
/// (`recruit_reach`).
pub(crate) const RECRUIT: i64 = 12;

/// How far an alarm recruits for a breed of this recruitment (0 to 100):
/// 12 cells at 50, 16 at 90.
pub(crate) fn recruit_reach(recruitment: u8) -> i64 {
    RECRUIT * (50 + i64::from(recruitment.min(100))) / 100
}

/// Whether a member answers an alarm by going to it: soldiers, and workers
/// and scouts of a breed that fights; never the queen.
pub(crate) fn answers(caste: Caste, orders: &Orders) -> bool {
    match caste {
        Caste::Queen => false,
        Caste::Soldier => true,
        Caste::Worker | Caste::Scout => orders.fights(),
    }
}

/// Sets a member at rest about its colony's goal, if its caste has an errand
/// in it and the roll says now. Whether it set out.
pub(crate) fn errand(mob: &mut Mob, orders: &Orders, tick: u64) -> bool {
    let Some(member) = mob.hive else { return false };
    if mob.doing != Doing::Idle {
        return false;
    }
    let weights = orders.weights;
    let (at, weight) = match (orders.goal, member.caste) {
        (Goal::Forage { at }, Caste::Worker) => (at, weights.foraging),
        (Goal::Expand { toward }, Caste::Scout) => (toward, weights.scouting),
        (Goal::Broken, Caste::Worker | Caste::Scout | Caste::Soldier) if !orders.fights() => {
            if roll(mob, tick, 0) % ODDS < u64::from(weights.scouting) {
                mob.doing = Doing::Settling {
                    steps_left: SETTLING_STEPS,
                };
                return true;
            }
            return false;
        }
        _ => return false,
    };
    if roll(mob, tick, 0) % ODDS >= u64::from(weight) {
        return false;
    }
    let spread = |n: i64| (roll(mob, tick, n) % (2 * SPREAD as u64 + 1)) as i64 - SPREAD;
    let at = (at.0 + spread(1), at.1 + spread(2));
    mob.doing = Doing::Investigating {
        at,
        since: tick,
        looking: None,
    };
    true
}

/// An alarm laid at `at` reaches this member: it is woken, and goes to look
/// if it answers alarms and is at rest or about an errand. Whether it set out.
pub(crate) fn recruited(mob: &mut Mob, orders: &Orders, at: (i64, i64), tick: u64) -> bool {
    let Some(member) = mob.hive else { return false };
    if cells_apart(at, mob.position) > recruit_reach(orders.weights.recruitment) {
        return false;
    }
    mob.think.wake(super::super::think::Wake::Alarm);
    let errand = matches!(
        mob.doing,
        Doing::Idle
            | Doing::Settling { .. }
            | Doing::GoingHome { .. }
            | Doing::Investigating { .. }
    );
    if !answers(member.caste, orders) || !errand {
        return false;
    }
    mob.doing = Doing::Investigating {
        at,
        since: tick,
        looking: None,
    };
    true
}

fn roll(mob: &Mob, tick: u64, n: i64) -> u64 {
    let (high, low) = mob.id.0.as_u64_pair();
    Seed::new(high ^ low).derive("errand").at(&[tick as i64, n])
}
