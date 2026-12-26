//! What a wind-up sounds like, heard once, as it begins.

use shared::noise::{Loudness, Noise, Source};
use shared::spot::Spot;

use super::{Act, Fight};

/// How far a breath being drawn is heard, in cells: as an alarm call.
const BREATH_CELLS: u16 = 12;

impl Act {
    /// The noise beginning this makes at `at`: a strike by its weapon's
    /// loudness, a kick or a bash a fight's usual, noisy work its own. None
    /// for quiet work, nor for what makes a noise of its own when it happens:
    /// a spell cast, a shot loosed, a door kicked.
    pub(crate) fn noise(&self, at: Spot) -> Option<Noise> {
        match self {
            Self::Strike(swing) => Some(Noise::blow(at, swing.weapon.loudness)),
            Self::Kick(_) | Self::Bash(_) => Some(Noise::blow(at, Loudness::Ordinary)),
            Self::FellTree { .. }
            | Self::CutKindling(_)
            | Self::Woodwork
            | Self::Smith
            | Self::Repair(_) => Some(Noise::new(Source::Work, at)),
            Self::Breathe { .. } => Some(Noise::call(at, BREATH_CELLS)),
            _ => None,
        }
    }
}

impl Fight {
    /// The noise of a wind-up begun since this was last asked, at `at`: each
    /// is heard once, not every tick until it lands. For asking every tick.
    pub(crate) fn begins(&mut self, at: Spot) -> Option<Noise> {
        let lands_at = self.pending.map(|pending| pending.lands_at);
        let new = lands_at != std::mem::replace(&mut self.heard, lands_at);
        let pending = self.pending.filter(|_| new)?;
        pending.act.noise(at)
    }

    /// What is winding up lands this many ticks later: the same wind-up
    /// still, not heard to begin again.
    pub(crate) fn put_off(&mut self, ticks: u64) {
        let Some(pending) = self.pending.as_mut() else {
            return;
        };
        if self.heard == Some(pending.lands_at) {
            self.heard = Some(pending.lands_at + ticks);
        }
        pending.lands_at += ticks;
    }

    /// What is winding up lands this many ticks sooner, as if never put off
    /// by them.
    pub(crate) fn bring_on(&mut self, ticks: u64) {
        let Some(pending) = self.pending.as_mut() else {
            return;
        };
        let lands_at = pending.lands_at.saturating_sub(ticks);
        if self.heard == Some(pending.lands_at) {
            self.heard = Some(lands_at);
        }
        pending.lands_at = lands_at;
    }
}

#[cfg(test)]
mod tests;
