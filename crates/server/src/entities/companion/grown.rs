//! How far a mob has grown. A wild one's age goes round by its id and the
//! world's clock (`shared::livestock::age`); a pet grows up and then stays
//! grown (owner), whatever planet's clock it is under.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::livestock::{Stage, stage_of};

use super::super::Mob;

/// The furthest stage of life a pet has reached: `reached` so far, or where
/// its age has it now, this many game minutes into the world's life.
pub(crate) fn furthest(
    reached: Option<Stage>,
    (kind, id): (CreatureKind, Id),
    world_minutes: u64,
) -> Stage {
    let now = stage_of(kind, id, world_minutes);
    reached.map_or(now, |reached| reached.max(now))
}

impl Mob {
    /// Its stage of life, this many game minutes into the world's life.
    pub(crate) fn stage(&self, world_minutes: u64) -> Stage {
        (self.companion.as_ref())
            .and_then(|tie| tie.stage)
            .unwrap_or_else(|| stage_of(self.kind, self.id, world_minutes))
    }
}

#[cfg(test)]
mod tests;
