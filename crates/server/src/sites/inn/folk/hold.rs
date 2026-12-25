//! One of the staff waiting where they stand while a player talks to or
//! trades with them.

use shared::id::Id;

use super::SECOND;
use crate::ServerWorld;
use crate::entities::Doing;
use crate::storage::SiteId;

/// How long they wait, talked to, for a trade to be opened, in seconds
/// (first guess).
pub(crate) const TALKED_TO: u64 = 8;

/// How long they still wait once a trade has closed, in seconds: asked for
/// every tick while it is open.
pub(crate) const TRADING: u64 = 2;

/// Has `with`, one of the staff on `place`, stay where they are for at least
/// this many `seconds`. Nothing for anyone else.
pub(crate) fn hold_staff(world: &mut ServerWorld, place: (SiteId, u32), with: Id, seconds: u64) {
    let until = world.action_clock.ticks() + seconds * SECOND;
    let folk = world.populations.3.0.get_mut(&place);
    let worker = folk.and_then(|folk| folk.staff.iter_mut().find(|worker| worker.id == with));
    let Some(worker) = worker else {
        return;
    };
    worker.held = worker.held.max(Some(until));
    let population = world.populations.0.get_mut(&place);
    let mob = population.and_then(|on| on.mobs.iter_mut().find(|mob| mob.id == with));
    if let Some(mob) = mob {
        mob.doing = Doing::Idle;
    }
}
