//! How each caste follows its colony's orders about someone it sees, reusing
//! the other brains' ways (`choice::Wants`): workers and scouts keep away
//! like prey unless their breed fights; soldiers guard and answer alarms like
//! a predator; the queen fights only in her chamber. Members are expendable
//! while the queen lives; once she is dead they scatter or fight on by breed.

use shared::behaviour::Caste;
use shared::sheet::Feeling;

use super::super::choice::Wants;
use super::super::queen::CHAMBER;
use super::super::{Mob, Spot, cells_apart};
use super::{Goal, Orders};

/// How near an alarm scent someone is turned on as its cause, in cells.
pub(crate) const ALARM_REACH: i64 = 6;
/// How near a worker or scout lets someone come before it steps away, in cells.
pub(crate) const SHY_REACH: i64 = 4;
/// How near the queen's home soldiers stand between her and strangers, in cells.
pub(crate) const GUARD_REACH: i64 = 9;

/// What a hive member wants of `spot`, whom it feels `feeling` towards, by
/// its caste and its colony's orders; `None` for one in no hive, or before
/// its hive has first thought.
pub(in crate::entities) fn colony_wants(mob: &Mob, spot: &Spot, feeling: Feeling) -> Option<Wants> {
    let member = mob.hive?;
    let orders = mob.think.orders?;
    if matches!(feeling, Feeling::Friendly | Feeling::None) {
        return Some(Wants::Nothing);
    }
    let targeted = match orders.goal {
        Goal::Defend { against, .. } if against == spot.id => true,
        _ => (orders.alarm).is_some_and(|at| cells_apart(spot.position, at) <= ALARM_REACH),
    };
    let away = match cells_apart(mob.position, spot.position) <= SHY_REACH {
        true => Wants::KeepAway,
        false => Wants::Nothing,
    };
    Some(match (member.caste, orders.goal) {
        (Caste::Queen, _) if cells_apart(spot.position, mob.home) <= CHAMBER + 1 => Wants::Attack,
        (Caste::Queen, _) => Wants::Nothing,
        (_, Goal::Broken) if orders.fights() => Wants::Attack,
        (_, Goal::Broken) => away,
        (Caste::Soldier, _) if targeted => Wants::Attack,
        (Caste::Soldier, _) => match guards(&orders, spot) {
            true => Wants::Guard,
            false => Wants::Nothing,
        },
        (Caste::Worker | Caste::Scout, _) if targeted && orders.fights() => Wants::Attack,
        (Caste::Worker | Caste::Scout, _) => away,
    })
}

/// Whether soldiers stand between `spot` and their queen.
fn guards(orders: &Orders, spot: &Spot) -> bool {
    (orders.queen_at).is_some_and(|queen| cells_apart(spot.position, queen) <= GUARD_REACH)
}

/// Whether a member, harmed, gets away rather than fighting back: workers
/// and scouts of a breed that doesn't fight, and anyone of a broken colony
/// that scatters. Cornered, it may still break out (`breakout`).
pub(in crate::entities) fn flees_harm(mob: &Mob) -> bool {
    let (Some(member), Some(orders)) = (mob.hive, mob.think.orders) else {
        return false;
    };
    match (member.caste, orders.goal) {
        (Caste::Queen, _) => false,
        (_, Goal::Broken) => !orders.fights(),
        (Caste::Soldier, _) => false,
        (Caste::Worker | Caste::Scout, _) => !orders.fights(),
    }
}

/// Whether a member is expendable: while its queen lives, soldiers, the
/// queen, and workers and scouts of a breed that fights know no fear.
pub(in crate::entities) fn expendable(mob: &Mob) -> bool {
    let (Some(member), Some(orders)) = (mob.hive, mob.think.orders) else {
        return false;
    };
    orders.queen_at.is_some()
        && (matches!(member.caste, Caste::Soldier | Caste::Queen) || orders.fights())
}
