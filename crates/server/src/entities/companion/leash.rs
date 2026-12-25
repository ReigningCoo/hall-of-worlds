//! How far from its owner a hireling goes after an enemy: as far as its
//! script lets it, and never far while it follows them, so one running away
//! doesn't lead it off.

use shared::companion::Stance;

use super::super::{Doing, Mob, cells_apart};

/// How far from its owner an enemy may be for a hireling that follows them
/// to go after it, in cells (Claude): about as far as a shot is fought at.
const FOLLOW_LEASH: i64 = 10;
/// The same for one keeping its distance and shooting or casting, which
/// needn't go all the way.
const FOLLOW_LEASH_AFAR: i64 = 2 * FOLLOW_LEASH;
/// How much further an enemy it is already after may get before it gives up,
/// so that it doesn't turn back and forth at the end of its leash.
const SLACK: i64 = 2;

impl Mob {
    /// How far from its owner an enemy may be for it to go after them; `None`
    /// if there is no limit, or it is no hireling.
    pub(super) fn leash(&self) -> Option<i64> {
        let (def, tie) = (self.script_def()?, self.companion.as_ref()?);
        let follows = matches!(tie.stance, Stance::Follow | Stance::GuardMe);
        let following = follows.then_some(match def.keeps_range {
            true => FOLLOW_LEASH_AFAR,
            false => FOLLOW_LEASH,
        });
        [def.leash, following].into_iter().flatten().min()
    }

    /// Whether it is going after someone who has got too far from its owner,
    /// at `owner`: not while they are beside it.
    pub(super) fn past_leash(&self, owner: (i64, i64)) -> bool {
        let (Some(leash), Doing::Going { last_seen, .. }) = (self.leash(), self.doing) else {
            return false;
        };
        !self.following_owner()
            && cells_apart(owner, last_seen) > leash + SLACK
            && cells_apart(self.position, last_seen) > 1
    }
}

#[cfg(test)]
mod tests;
