//! Hunting with snares (traps plan PR 10): a snare or jaw trap a character
//! left in the open wilderness may catch small game once a game hour, by
//! their Survival › Hunting › Trapping when they set it and its quality. A
//! catch springs it and holds the animal alive for `CATCH_LIVES_SECONDS`, then
//! dead and spoiling, as long as the trap stays (owner), to butcher. What lives
//! there is `mob::small_game`; every number is Claude's first guess.

use super::{Device, SetTrap, TrapPiece};
use crate::combat::quality_factor;
use crate::creature::CreatureKind;
use crate::id::Id;

/// Game minutes between one look for a catch and the next.
pub const CATCH_MINUTES: u64 = 60;
/// How long a catch lives, in seconds: a real day (owner, 2026-12-24), of the
/// two its trap stays (`OWN_TRAP_SECONDS`).
pub const CATCH_LIVES_SECONDS: u64 = 24 * 60 * 60;
/// The heaviest animal a snare holds, and a jaw trap, in grams.
pub const SNARE_GAME_GRAMS: u32 = 12_000;
pub const JAW_GAME_GRAMS: u32 = 30_000;
/// A catch's chance a game hour, per mille: at no Trapping, more a percent
/// of it, at most `CATCH_MOST_PER_MILLE` (all at Common, × quality).
pub const CATCH_BASE_PER_MILLE: u32 = 15;
pub const CATCH_PER_PERCENT: u32 = 1;
pub const CATCH_MOST_PER_MILLE: u32 = 250;
/// Most game hours looked back over at once (a server asleep for a week
/// catches no more than a day's worth).
pub const MOST_HOURS_AT_ONCE: u64 = 24;

/// What kind of trap hunts: snares and jaw traps.
pub const fn hunts(piece: TrapPiece) -> bool {
    matches!(piece, TrapPiece::Device(Device::Snare | Device::JawTrap))
}

/// The heaviest game `piece` catches, in grams; 0 for what doesn't hunt.
pub const fn game_grams(piece: TrapPiece) -> u32 {
    match piece {
        TrapPiece::Device(Device::Snare) => SNARE_GAME_GRAMS,
        TrapPiece::Device(Device::JawTrap) => JAW_GAME_GRAMS,
        _ => 0,
    }
}

impl SetTrap {
    /// Its chance of a catch each game hour, per mille: none unless a
    /// character's snare or jaw trap, ready, in the open wilderness.
    pub fn catch_per_mille(&self) -> u32 {
        if !hunts(self.piece) || self.catches_players() || self.spent {
            return 0;
        }
        let skill = CATCH_BASE_PER_MILLE + CATCH_PER_PERCENT * u32::from(self.trapping.min(100));
        let scaled = u64::from(skill) * quality_factor(self.quality) / 1000;
        (scaled as u32).min(CATCH_MOST_PER_MILLE)
    }
}

/// What trap `trap` catches in game hour `hour` (game minutes ÷
/// `CATCH_MINUTES`) at `per_mille`, among `game` (`mob::small_game`): a
/// hashed roll, the same for the same trap and hour.
pub fn caught(
    trap: Id,
    hour: u64,
    per_mille: u32,
    game: &[(CreatureKind, u64)],
) -> Option<CreatureKind> {
    let seed = trap.seed().derive("snare catch");
    if seed.at(&[hour as i64, 0]) % 1000 >= u64::from(per_mille) {
        return None;
    }
    let total: u64 = game.iter().map(|&(_, weight)| weight).sum();
    if total == 0 {
        return None;
    }
    let mut left = seed.at(&[hour as i64, 1]) % total;
    game.iter().find_map(|&(kind, weight)| {
        let here = left < weight;
        left -= weight.min(left);
        here.then_some(kind)
    })
}
