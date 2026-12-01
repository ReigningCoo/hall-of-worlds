//! Which seats are free, and choosing one.

use super::Folk;
use crate::entities::Mob;

impl Folk {
    /// Seats nobody sits on or is going to, and no player stands on
    /// (`standing`).
    pub(super) fn free_seats(&self, mobs: &[Mob], standing: &[(i64, i64)]) -> Vec<usize> {
        let mut taken = vec![false; self.seats.len()];
        for seat in mobs.iter().filter_map(|mob| mob.inn?.seat()) {
            taken[seat] = true;
        }
        (0..self.seats.len())
            .filter(|&seat| !taken[seat] && !standing.contains(&self.seats[seat].at))
            .collect()
    }

    /// A free seat rolled for `what` at `tick`, not at table `not_at`.
    pub(super) fn pick_seat(
        &self,
        free: &[usize],
        (what, tick): (i64, u64),
        not_at: Option<usize>,
    ) -> Option<usize> {
        let elsewhere: Vec<usize> = (free.iter().copied())
            .filter(|&seat| Some(self.seats[seat].table) != not_at)
            .collect();
        let roll = self.roll(what, tick) as usize;
        (!elsewhere.is_empty()).then(|| elsewhere[roll % elsewhere.len()])
    }

    /// The patrons sitting on their seats, as indices into `mobs`.
    pub(super) fn seated(mobs: &[Mob]) -> Vec<usize> {
        (0..mobs.len())
            .filter(|&index| mobs[index].inn.and_then(|role| role.seated_on()).is_some())
            .collect()
    }
}
