//! Ensnaring (blunt weapons plan PR 8, owner 2026-12-01): chains, cords and
//! jointed staves wind round whoever they strike, and a whip's lash wraps
//! round them now and then, more often with skill. Either trips or slows its
//! target as bolas do (`ranged::bolas`: tripped round the legs, slowed
//! elsewhere); putting it on is the server's. Numbers are first guesses.

use super::{BluntForm, Family, Head};

/// How a blunt weapon ensnares whoever it strikes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snare {
    /// Every blow winds round them: chain and cord weapons, the chain whip,
    /// the three-section staff.
    Winds,
    /// A lash wraps round them by a chance growing with skill
    /// (`wrap_per_mille`): every other whip.
    Wraps,
}

/// A whip's chance per mille of wrapping round its target: at no skill, and
/// at 100%.
pub const WRAP_PER_MILLE: (u64, u64) = (100, 500);

impl BluntForm {
    /// How it ensnares whoever it strikes, if it does.
    pub fn snare(&self) -> Option<Snare> {
        match self.family {
            Family::Chain => Some(Snare::Winds),
            Family::Whip if self.head_kind == Head::Rods => Some(Snare::Winds),
            Family::Whip => Some(Snare::Wraps),
            Family::Flail if self.sections >= 3 => Some(Snare::Winds),
            _ => None,
        }
    }
}

impl Snare {
    /// Its chance per mille of ensnaring with a blow at `skill` % (the
    /// weapon's skill).
    pub fn per_mille(self, skill: u64) -> u64 {
        match self {
            Self::Winds => 1000,
            Self::Wraps => wrap_per_mille(skill),
        }
    }
}

/// A whip's chance per mille of wrapping round its target at `skill` %:
/// `WRAP_PER_MILLE` from none to full skill, evenly between.
pub fn wrap_per_mille(skill: u64) -> u64 {
    let (least, most) = WRAP_PER_MILLE;
    least + (most - least) * skill.min(100) / 100
}
