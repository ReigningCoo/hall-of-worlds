//! Someone a mob found no way to reach (mob combat abilities plan PR 11): a
//! wolf can't get through the fence round a pasture, so it gives up on the
//! deer inside, and isn't to choose them again at its next think and give up
//! once more, over and over. It leaves them be for a while.

use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;

use super::Think;

/// How long a mob leaves someone be after finding no way to them.
pub(crate) const LEFT_FOR: u64 = 10 * ACTION_TICKS_PER_SECOND as u64;

impl Think {
    /// It found no way to `who` at `tick`.
    pub(crate) fn no_way_to(&mut self, who: Id, tick: u64) {
        self.out_of_reach = Some((who, tick + LEFT_FOR));
    }

    /// Whether it is leaving `who` be at `tick`, having found no way to them.
    pub(crate) fn out_of_reach(&self, who: Id, tick: u64) -> bool {
        (self.out_of_reach).is_some_and(|(id, until)| id == who && tick < until)
    }
}
