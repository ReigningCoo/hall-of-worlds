//! A companion keeping near its owner, or to the place it was told to stay,
//! whenever it isn't fighting or keeping away from someone; and how long it
//! stays shaken after getting up in a fight.

use super::super::{Doing, FRIENDLY_GAP, Mob, Spot, cells_apart};

/// How far from its owner a companion lets itself be before it goes after
/// them, in cells (Claude): a cell more than it stops at, so it doesn't step
/// back and forth.
pub(super) const FOLLOW_GAP: i64 = FRIENDLY_GAP + 1;
/// How long a companion shaken by being knocked out stays so once it sees
/// no enemy, in ticks (Claude: 20 s).
const CALM_TICKS: u64 = 20 * 20;

impl Mob {
    /// Whether it is a companion going after its owner as a friend.
    pub(in crate::entities) fn following_owner(&self) -> bool {
        let Some(tie) = &self.companion else {
            return false;
        };
        matches!(self.doing, Doing::Going { after, gap, .. } if after == tie.owner && gap == FRIENDLY_GAP)
    }
}

/// A companion's own mind, after it has sensed its level (`think::mind`):
/// knocked out it does nothing; otherwise, when it is doing nothing of its
/// own, it goes after its owner (`spots`: the players on its level) once
/// they are further than `FOLLOW_GAP`, or back to where it was told to stay.
/// Whether it was at rest before and so needs a turn. Nothing for any other
/// mob.
pub(in crate::entities) fn mind_follow(mob: &mut Mob, spots: &[Spot], tick: u64) -> bool {
    let fighting = !mob.foes.fights.is_empty();
    let Some(tie) = mob.companion.as_mut() else {
        return false;
    };
    if tie.out {
        mob.doing = Doing::Idle;
        mob.target = None;
        return false;
    }
    tie.shaken = match tie.shaken {
        Some(_) if fighting => Some(tick),
        Some(seen) if tick.saturating_sub(seen) > CALM_TICKS => None,
        shaken => shaken,
    };
    let owner = spots.iter().find(|spot| spot.id == tie.owner);
    let goal = match (tie.stay, owner) {
        (Some(stay), _) => Some((stay, None)),
        (None, Some(owner)) => Some((owner.position, Some(owner))),
        (None, None) => None,
    };
    let Some((at, owner)) = goal else {
        return false;
    };
    // Where it goes back to when it has given up on someone.
    mob.home = at;
    let own_way = !matches!(
        mob.doing,
        Doing::Idle | Doing::GoingHome { .. } | Doing::Settling { .. }
    ) && !mob.following_owner();
    if own_way {
        return false;
    }
    let was_idle = mob.doing == Doing::Idle;
    match owner {
        Some(owner) if cells_apart(owner.position, mob.position) > FOLLOW_GAP => {
            mob.doing = Doing::Going {
                after: owner.id,
                last_seen: owner.position,
                gap: FRIENDLY_GAP,
            };
        }
        Some(_) => return false,
        None if mob.position != at && mob.doing == Doing::Idle => mob.walk_to(at, tick),
        None => return false,
    }
    mob.target = None;
    was_idle && mob.doing != Doing::Idle
}
