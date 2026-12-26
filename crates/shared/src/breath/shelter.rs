//! A held shield against a breath: it keeps off as much as it covers of its
//! bearer, from the sides it guards (`combat::shield_share`), more with the
//! guard raised (Defend). A breath goes round what a shield doesn't cover, so
//! this is a share, not a chance. The shield and the bearer's resistance
//! together never take off more than three quarters (`combat::LEAST_TAKEN`),
//! unless the resistance alone does.

use crate::body::Layout;
use crate::combat::{Fighter, LEAST_TAKEN, shield_share};
use crate::hit_location::Sector;
use crate::shield::{MOST_COVER, cover_of};
use crate::vitals::Points;

impl Fighter<'_> {
    /// What gets past its shield of a breath from `sector`, per mille: all of
    /// it with none, or from behind.
    pub fn breath_past_shield(&self, sector: Sector) -> u64 {
        let frame = Layout::of(self.kind).and_then(|layout| layout.worn_frame());
        let (Some(shield), Some((frame, _))) = (self.wielded.shield, frame) else {
            return 1000;
        };
        let cover = cover_of(shield.face_cm2, shield.size, (&frame, self.kind.def().size));
        let kept = u64::from(cover) * shield_share(shield.family, sector) / 1000
            * self.guard.defence
            / 1000
            * u64::from(shield.working)
            / 1000;
        1000 - kept.min(u64::from(MOST_COVER))
    }
}

/// What someone takes of `before`, `resisted` as a spell's harm is, with only
/// `past` per mille getting past their shield.
pub fn sheltered(before: Points, resisted: Points, past: u64) -> Points {
    let least = u64::from(before.milli()) * LEAST_TAKEN / 1000;
    let resisted = u64::from(resisted.milli());
    let left = (resisted * past / 1000).max(least.min(resisted));
    Points(left as u32)
}
