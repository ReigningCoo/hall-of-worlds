//! A companion sneaking with its owner: while it sees them it sneaks when
//! they do; out of sight it keeps to what it last saw (Claude's choice), so
//! it goes on creeping until it sees them stand up. Knocked out, or with its
//! owner not on its level, it stops. Sneaking, it moves no quicker than a
//! sneaking pace and its steps are quieter (`run.rs`, `steps.rs`).

use shared::dungeon::Level;

use super::super::alert::in_view;
use super::super::{Mob, Spot};

/// Copies its owner's sneaking (`spots`: the players on its level) when it
/// sees them. Nothing for any other mob.
pub(super) fn copy_sneaking(mob: &mut Mob, level: &Level, spots: &[Spot]) {
    let Some(tie) = mob.companion.as_ref() else {
        return;
    };
    let owner = spots.iter().find(|spot| spot.id == tie.owner);
    let sneaking = match owner {
        _ if tie.out => false,
        None => false,
        Some(owner) if in_view(mob, level, owner) => owner.sneaking,
        Some(_) => tie.sneaking,
    };
    if let Some(tie) = mob.companion.as_mut() {
        tie.sneaking = sneaking;
    }
}

impl Mob {
    /// Whether it is a companion sneaking with its owner: shown crouching.
    pub(crate) fn sneaking(&self) -> bool {
        self.companion.as_ref().is_some_and(|tie| tie.sneaking)
    }
}
