//! Swooping (dragons plan PR 4): a flyer that walks too (`flight::walks_too`),
//! up in a fight, first goes high and draws off, facing whoever it fights and
//! readier to breathe (`breath.rs`), then dives at them low and quick to
//! strike, and lands (`shared::flight`'s `next_walking` keeps the time). High,
//! only shots and spells reach it; low or landed, blows do.

use shared::clearance::check_segment_by;
use shared::dungeon::Level;
use shared::energy::site_move_cost;
use shared::flight::{Flight, walks_too};
use shared::movement::mob_can_stand_by;
use shared::spot::CELL_SPAN;

use super::{ATTACK_GAP, Doing, Mob, Spot, Taken, cells_apart};

/// How far off it draws from whoever it fights, in cells.
const DRAWS_OFF: i64 = 5;
/// What a dive leaves of a move's cost, per mille: half as much, twice as fast.
const DIVE_PER_MILLE: u64 = 500;

impl Mob {
    /// Whoever it is swooping at, and how high it is, if it is up in a fight.
    fn swooping(&self) -> Option<(shared::id::Id, Flight)> {
        let up = self.flight().filter(|&flight| flight != Flight::Landed)?;
        match self.doing {
            Doing::Going { after, gap, .. } if gap == ATTACK_GAP && walks_too(self.kind) => {
                Some((after, up))
            }
            _ => None,
        }
    }

    /// Whoever it keeps its eyes on, drawing off high.
    pub(super) fn circles(&self) -> Option<shared::id::Id> {
        let (after, up) = self.swooping()?;
        (up == Flight::High).then_some(after)
    }
}

/// High over a fight, it draws off from whoever it fights: a cell further, if
/// there is room. What it cost; `None` to carry on as it would.
pub(super) fn draw_off(mob: &mut Mob, level: &Level, spots: &[Spot], taken: &Taken) -> Option<u32> {
    let after = mob.circles()?;
    let foe = spots.iter().find(|spot| spot.id == after)?;
    if cells_apart(mob.position, foe.position) >= DRAWS_OFF {
        return None;
    }
    let (size, footing) = mob.mover();
    let from = mob.spot;
    let away = (-1..=1)
        .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
        .filter(|&way| way != (0, 0))
        .filter_map(|(dx, dy)| {
            let to = from.offset(dx * CELL_SPAN, dy * CELL_SPAN);
            let (x, y) = to.cell();
            let free = mob_can_stand_by(level, footing, x, y) && !taken.contains(&(x, y));
            let passage = check_segment_by(level, size, footing, from, to).filter(|_| free)?;
            (passage.squeeze_per_mille == 1000).then_some(to)
        })
        .max_by_key(|to| (to.distance_squared(foe.at), to.x, to.y))
        .filter(|to| to.distance_squared(foe.at) > from.distance_squared(foe.at))?;
    mob.place(away);
    Some(site_move_cost(from, away))
}

/// What a move costing `cost` takes it: less, diving at someone.
pub(super) fn dived(mob: &Mob, cost: u32) -> u32 {
    match mob.swooping() {
        Some((_, Flight::Low)) if cost > 0 => {
            (u64::from(cost) * DIVE_PER_MILLE / 1000).max(1) as u32
        }
        _ => cost,
    }
}

#[cfg(test)]
mod tests;
