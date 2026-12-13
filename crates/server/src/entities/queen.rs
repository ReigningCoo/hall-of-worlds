//! A hive's queen stays in her chamber (mob combat abilities plan PR 12): she
//! never steps further than `CHAMBER` cells from where she was laid down, so
//! she fights there, and fleeing goes round it. Her hive's behaviour round her
//! is plan PR 13's.

use shared::behaviour::Caste;

use super::{Mob, cells_apart};

/// How far from her home a queen may go, in cells.
pub(super) const CHAMBER: i64 = 3;

/// Whether a step to `to` would take a queen out of her chamber.
pub(super) fn leaves_chamber(mob: &Mob, to: (i64, i64)) -> bool {
    let queen = mob.hive.is_some_and(|member| member.caste == Caste::Queen);
    queen && cells_apart(to, mob.home) > CHAMBER
}

#[cfg(test)]
mod tests;
