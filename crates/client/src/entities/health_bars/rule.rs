//! Who has a health bar now, and in which colour (owner,
//! 2026-12-23): red for enemies, always while in sight; green for friends and
//! blue for the rest, near a fight or hurt; anyone pointed at or targeted.

use bevy::math::DVec2;
use shared::sheet::Feeling;

use crate::common::Attitude;

/// How near the player or their target counts as near a fight, in cells
/// (Claude's first guess).
pub(super) const NEAR_FIGHT: f64 = 10.0;
/// How long after the last attack a fight is over, in seconds (Claude's first
/// guess; as long as Health waits to refill, `shared::vitals::CALM_AFTER`).
pub(super) const FIGHT_SECONDS: f64 = 10.0;

/// The bar's colour: green for the player and theirs (`ours`: themselves,
/// their companions, their group and its companions) whatever they feel, else
/// by feeling. Other players have none, and are blue with the neutral.
pub(super) fn attitude(ours: bool, feeling: Feeling) -> Attitude {
    match feeling {
        _ if ours => Attitude::Friendly,
        Feeling::Unfriendly => Attitude::Unfriendly,
        Feeling::Friendly => Attitude::Friendly,
        Feeling::Neutral | Feeling::None => Attitude::Neutral,
    }
}

/// What a bar depends on besides whose it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Now {
    /// Not at full Health.
    pub hurt: bool,
    /// Pointed at, or the target.
    pub chosen: bool,
    /// Near the player's fight (`near_fight`).
    pub near_fight: bool,
}

/// Whether someone in sight has a bar.
pub(super) fn shown(attitude: Attitude, now: Now) -> bool {
    attitude == Attitude::Unfriendly || now.hurt || now.chosen || now.near_fight
}

/// The player's fight: when the last attack was, and where they and their
/// target stand (in cells).
#[derive(Clone, Copy, Debug)]
pub(super) struct Fight {
    pub last_attack: Option<f64>,
    pub player: DVec2,
    pub target: Option<DVec2>,
}

impl Fight {
    /// Whether someone at `at` is near it at `now` (seconds).
    pub fn near(&self, at: DVec2, now: f64) -> bool {
        let fighting = (self.last_attack).is_some_and(|last| now - last < FIGHT_SECONDS);
        fighting
            && [Some(self.player), self.target]
                .into_iter()
                .flatten()
                .any(|from| from.distance(at) <= NEAR_FIGHT)
    }
}

#[cfg(test)]
mod tests;
