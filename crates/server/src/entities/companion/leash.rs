//! How far from its owner a hireling or a pet goes after an enemy: a hireling
//! as far as its script lets it, and neither far while it follows them, so
//! one running away doesn't lead it off.

use shared::companion::{CompanionKind, Stance};

use super::super::{Doing, Mob, cells_apart};

/// How far from its owner an enemy may be for a hireling or pet that follows
/// them to go after it, in cells (Claude): about as far as a shot is fought at.
const FOLLOW_LEASH: i64 = 10;
/// The same for a hireling keeping its distance and shooting or casting, which
/// needn't go all the way.
const FOLLOW_LEASH_AFAR: i64 = 2 * FOLLOW_LEASH;
/// How much further an enemy it is already after may get before it gives up,
/// so that it doesn't turn back and forth at the end of its leash.
const SLACK: i64 = 2;

impl Mob {
    /// How far from its owner an enemy may be for it to go after them; `None`
    /// if there is no limit: a pet guarding a spot or out scouting has none,
    /// as it is meant to be away from them, nor has anyone else.
    pub(super) fn leash(&self) -> Option<i64> {
        let tie = self.companion.as_ref()?;
        let scouting = (tie.tricks.scout.as_ref()).is_some_and(|scout| !scout.back);
        let def = match tie.kind {
            CompanionKind::Hireling => Some(tie.script.def()),
            CompanionKind::Pet if tie.guarding().is_none() && !scouting => None,
            _ => return None,
        };
        let follows = matches!(tie.stance, Stance::Follow | Stance::GuardMe);
        let afar = def.as_ref().is_some_and(|def| def.keeps_range);
        let following = follows.then_some(match afar {
            true => FOLLOW_LEASH_AFAR,
            false => FOLLOW_LEASH,
        });
        let by_script = def.as_ref().and_then(|def| def.leash);
        [by_script, following].into_iter().flatten().min()
    }

    /// Whether it is going after someone who has got too far from its owner,
    /// at `owner`: not while they are beside it. One following a scent has no
    /// one in sight, so it is itself that has got too far.
    pub(super) fn past_leash(&self, owner: (i64, i64)) -> bool {
        let (Some(leash), Some(tie)) = (self.leash(), self.companion.as_ref()) else {
            return false;
        };
        let too_far = |cell| cells_apart(owner, cell) > leash + SLACK;
        match self.doing {
            Doing::Going { last_seen, .. } => {
                !self.following_owner()
                    && too_far(last_seen)
                    && cells_apart(self.position, last_seen) > 1
            }
            Doing::Tracking { after, .. } => after != tie.owner && too_far(self.position),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests;
