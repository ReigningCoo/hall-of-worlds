//! Which of a level's mobs think this tick, within the budget.

use super::Think;

/// At most this many mobs think a tick on one level: the woken first, then
/// those whose timers are longest past. The rest wait a tick or more.
pub(super) const BUDGET: usize = 64;

/// Of `thinking` (each mob's place on its level and its `Think`), those
/// that think at `tick`, at most `budget`, in the order they think.
pub(super) fn pick<'a>(
    thinking: impl Iterator<Item = (usize, &'a Think)>,
    tick: u64,
    budget: usize,
) -> Vec<usize> {
    let mut due: Vec<(bool, u64, usize)> = thinking
        .filter(|(_, think)| think.due(tick))
        .map(|(index, think)| (think.woken.is_none(), think.next, index))
        .collect();
    due.sort_unstable();
    due.truncate(budget);
    due.into_iter().map(|(.., index)| index).collect()
}
