//! Each planet's roster (Bestiary plan PR 1, owner 2026-12-13): which wild and
//! monster kinds live on it, so planets feel different. The planet's secret
//! pois seed gives a mask of 32 bits; every such kind lists 2 or 3 bit places
//! (`roster.ron`) and lives on a planet when any of them is set. Kinds that
//! belong together share bits. Kept animals, people and townsfolk aren't
//! listed, and live everywhere.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::rng::Seed;
use crate::world::PoisSeed;

/// The fewest kinds a planet has, counting those that live everywhere.
pub const ROSTER_MIN: usize = 40;

/// How many of the mask's bits in 100 are set: tuned so a typical planet has
/// well over the fewest kinds, but not nearly every kind.
const BITS_PERCENT: u64 = 35;

/// The most times a mask is rolled again for having too few kinds.
const MOST_ROLLS: i64 = 64;

const BUILT_IN: &str = include_str!("roster.ron");

/// One kind's bits.
#[derive(Clone, Debug, Deserialize)]
struct Row {
    kind: CreatureKind,
    bits: Vec<u8>,
}

static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let rows: Vec<Row> =
        ron::from_str(BUILT_IN).unwrap_or_else(|error| panic!("the built-in roster: {error}"));
    for (at, row) in rows.iter().enumerate() {
        assert!(
            (2..=3).contains(&row.bits.len()) && row.bits.iter().all(|&bit| bit < 32),
            "{:?} needs 2 or 3 bits under 32",
            row.kind
        );
        assert!(
            rows[..at].iter().all(|other| other.kind != row.kind),
            "{:?} is in the roster twice",
            row.kind
        );
    }
    rows
});

/// A planet's roster: its mask of 32 bits. `Default` (and older saves' pois)
/// is every kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Roster(pub u32);

impl Default for Roster {
    fn default() -> Self {
        Self::EVERY
    }
}

impl Roster {
    /// Every kind lives here (development areas, older saves).
    pub const EVERY: Self = Self(u32::MAX);

    /// The roster of the planet whose secret pois seed (`WorldSeed::pois`) is
    /// `pois`: a mask rolled from it, rolled again from the next derived seed
    /// until the planet has at least `fewest()` kinds.
    pub fn of_planet(pois: impl Into<PoisSeed>) -> Self {
        let seed = pois.into().derive("roster");
        let rolled = (0..MOST_ROLLS)
            .map(|attempt| Self::rolled(seed, attempt))
            .find(|roster| roster.count() >= Self::fewest());
        rolled.unwrap_or(Self::EVERY)
    }

    /// The fewest kinds a planet has: `ROSTER_MIN`, but while the game has
    /// few kinds never more than three in four of them, so planets still
    /// differ.
    pub fn fewest() -> usize {
        ROSTER_MIN.min(CreatureKind::ALL.len() * 3 / 4)
    }

    /// One mask, each bit set `BITS_PERCENT` in 100.
    fn rolled(seed: Seed, attempt: i64) -> Self {
        let mask = (0..32i64)
            .filter(|&bit| seed.at(&[attempt, bit]) % 100 < BITS_PERCENT)
            .fold(0u32, |mask, bit| mask | 1 << bit);
        Self(mask)
    }

    /// Whether a kind lives on this planet: when any of its bits is set, or
    /// always for a kind with none (kept animals, people).
    pub fn has(self, kind: CreatureKind) -> bool {
        match Self::bits_of(kind) {
            Some(bits) => bits.iter().any(|&bit| self.0 & 1 << bit != 0),
            None => true,
        }
    }

    /// A kind's bits, `None` for a kind found on every planet.
    pub fn bits_of(kind: CreatureKind) -> Option<&'static [u8]> {
        ROWS.iter()
            .find(|row| row.kind == kind)
            .map(|row| row.bits.as_slice())
    }

    /// Every kind living on this planet, in `CreatureKind::ALL`'s order.
    pub fn kinds(self) -> Vec<CreatureKind> {
        CreatureKind::ALL
            .into_iter()
            .filter(|&kind| self.has(kind))
            .collect()
    }

    /// How many kinds live on this planet.
    pub fn count(self) -> usize {
        self.kinds().len()
    }

    /// `choices` less the kinds that don't live here, or all of them if none
    /// would be left.
    pub fn filter<T: Copy>(self, choices: &[(CreatureKind, T)]) -> Vec<(CreatureKind, T)> {
        let kept: Vec<_> = (choices.iter().copied())
            .filter(|&(kind, _)| self.has(kind))
            .collect();
        if kept.is_empty() {
            choices.to_vec()
        } else {
            kept
        }
    }
}

#[cfg(test)]
#[path = "roster_tests.rs"]
mod tests;
