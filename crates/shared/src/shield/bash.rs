//! How a shield's bash strikes (shields plan PR 7): blunt, with stab added by
//! what sticks out of its face. The bash's rules are `combat`'s `bash.rs`.

use super::{Boss, Extra, ShieldForm};
use crate::combat::Split;

/// What a spiked boss adds to a bash's stab, per mille.
pub const SPIKED_BOSS_STAB: u16 = 250;
/// What spikes on the face, a point, prongs or horns each add, per mille.
pub const EXTRA_STAB: u16 = 150;
/// A bash is never more than this much stab, per mille: it is still a
/// shield shoved, not a spear.
pub const MOST_BASH_STAB: u16 = 500;

impl ShieldForm {
    /// How its bash strikes: all blunt, unless a spiked boss, spikes, a
    /// point, prongs or horns add stab (first guesses).
    pub fn bash_split(&self) -> Split {
        let boss = match self.boss {
            Boss::Spiked => SPIKED_BOSS_STAB,
            _ => 0,
        };
        let sharp = [Extra::Spike, Extra::Point, Extra::Prongs, Extra::Horns];
        let extras = sharp.into_iter().filter(|&extra| self.extras.has(extra));
        let stab = (boss + extras.count() as u16 * EXTRA_STAB).min(MOST_BASH_STAB);
        Split::new(0, stab, 1000 - stab)
    }
}
