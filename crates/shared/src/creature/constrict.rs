//! Constrictors' coils (Bestiary plan PR 13): a python's or a wyrm's Coils blow that
//! harms wraps whoever it struck, held still (`ranged::Tangle::Constricted`,
//! the hold nets and snares use) for a while by the snake's Strength against
//! theirs. Nothing more than a size bigger than the snake is wrapped. Numbers
//! are first guesses.

use super::{CreatureKind, Size};
use crate::bonus::Effect;
use crate::combat::Natural;
use crate::ranged::{HOLD_MS, Tangle, hold};

/// How long coils hold someone as strong as the snake, in milliseconds.
pub const COILS_MS: u64 = 6_000;
/// The longest a wyrm's do: it is so much stronger than anyone that by Strength alone
/// they would be held nearly the whole of a fight, able to do nothing.
const WYRM_MS: u64 = 4_000;

impl CreatureKind {
    /// Whether a blow with `natural` from this kind wraps its target in
    /// coils.
    pub fn constricts(self, natural: Natural) -> bool {
        matches!((self, natural), (Self::Python | Self::Wyrm, Natural::Coils))
    }

    /// Whether this kind leaves its young as they hatch, so none are with it
    /// in the wild (snakes and wyrms).
    pub fn leaves_young(self) -> bool {
        matches!(self, Self::Python | Self::Viper | Self::Wyrm)
    }
}

/// How long coils from a snake of `strength` hold someone of `held`
/// Strength, in milliseconds: `COILS_MS` when even, longer the stronger the
/// snake, within `HOLD_MS`.
pub fn coils_ms(strength: u16, held: u16) -> u64 {
    let ms = COILS_MS * u64::from(strength.max(1)) / u64::from(held.max(1));
    ms.clamp(HOLD_MS.0, HOLD_MS.1)
}

/// The hold a harming blow with `natural` from a `snake` of `size` and
/// `strength` lays on someone of `held_size` and `held` Strength from `now`,
/// if it wraps them.
pub fn coiled(
    snake: CreatureKind,
    natural: Natural,
    size: Size,
    strength: u16,
    held_size: Size,
    held: u16,
    now: u64,
) -> Option<Effect> {
    let small_enough = (held_size as u8) <= (size as u8) + 1;
    (snake.constricts(natural) && small_enough).then(|| {
        let most = match snake {
            CreatureKind::Wyrm => WYRM_MS,
            _ => HOLD_MS.1,
        };
        hold(Tangle::Constricted, now, coils_ms(strength, held).min(most))
    })
}

#[cfg(test)]
mod tests;
