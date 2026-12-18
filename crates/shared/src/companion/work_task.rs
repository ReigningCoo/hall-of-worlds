//! What a hireling's `Task` asks (companions' home plan PRs 11 and 12): its
//! ability, how many runs, the bench its order names, and the items it
//! names for stand-ins (`stand_in`).

use super::stand_in::NamesItems;
use super::work::Task;
use crate::ability::Ability;
use crate::id::Id;

/// `$then` for every craft's order (bound as `$order`), `$else` for Cook
/// and Repair: one line in place of eight match arms.
macro_rules! each_order {
    ($task:expr, $order:ident => $then:expr, $else:expr) => {
        match $task {
            Task::Woodwork($order) => $then,
            Task::Smith($order) => $then,
            Task::Leatherwork($order) => $then,
            Task::Tailor($order) => $then,
            Task::Jewellery($order) => $then,
            Task::Glassblow($order) => $then,
            Task::Pottery($order) => $then,
            Task::Alchemy($order) => $then,
            Task::Cook { .. } | Task::Repair { .. } => $else,
        }
    };
}

impl Task {
    /// The ability it is done as (its animation, the panel it belongs to).
    pub fn ability(&self) -> Ability {
        match self {
            Self::Cook { .. } => Ability::Cook,
            Self::Repair { .. } => Ability::Repair,
            Self::Woodwork(_) => Ability::Woodwork,
            Self::Smith(_) => Ability::Smith,
            Self::Leatherwork(_) => Ability::Leatherwork,
            Self::Tailor(_) => Ability::Tailor,
            Self::Jewellery(_) => Ability::Jewellery,
            Self::Glassblow(_) => Ability::Glassblowing,
            Self::Pottery(_) => Ability::Pottery,
            Self::Alchemy(_) => Ability::Alchemy,
        }
    }

    /// How many runs it asks for (Repair one), before any limit.
    pub fn runs(&self) -> u32 {
        match self {
            Self::Cook { count, .. } => *count,
            other => each_order!(other, order => order.count, 1),
        }
    }

    /// The cell of the bench it asks for, if its order names one.
    pub fn bench(&self) -> Option<(i64, i64)> {
        each_order!(self, order => order.bench, None)
    }

    /// Its order's bench forgotten: worked with what is carried (a hireling
    /// away at the inn).
    pub fn forget_bench(&mut self) {
        each_order!(self, order => order.bench = None, ())
    }

    /// Its order's count set to `count` (each run of a hireling's is one).
    pub fn set_count(&mut self, count: u32) {
        match self {
            Self::Cook { count: had, .. } => *had = count,
            other => each_order!(other, order => order.count = count, ()),
        }
    }

    /// The items its order names (none for Cook and Repair), for the
    /// owner's patterns (`stand_in`).
    pub fn named(&self) -> Vec<Id> {
        let mut task = self.clone();
        task.names_mut().into_iter().map(|id| *id).collect()
    }
}

impl NamesItems for Task {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        each_order!(self, order => order.names_mut(), Vec::new())
    }
}
