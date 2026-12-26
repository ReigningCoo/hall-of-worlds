//! Addresses: 6 to 8 runes with a space after the third (owner), as on the
//! World Gates. Only the gates themselves ever hint at this in the game: no
//! page, tip or message for players may say it.

use core::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::{Mark, Word};
use crate::hall::{CODE_LENGTH, GateCode};

/// How many runes an address may have.
pub const ADDRESS_RUNES: RangeInclusive<usize> = 6..=8;
/// Where its space is: after this many runes.
pub const SPACE_AT: usize = 3;

/// An address's runes, without its space: two inscriptions of the same are a
/// pair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Address(Vec<u8>);

impl Address {
    /// The address one set of marks is, if it is one.
    pub(super) fn of(set: &[Mark]) -> Option<Self> {
        if set.get(SPACE_AT) != Some(&Mark::Space) {
            return None;
        }
        let rune = |&mark: &Mark| match mark {
            Mark::Rune(rune) => Word::of(rune).map(|_| rune),
            _ => None,
        };
        let (before, after) = (&set[..SPACE_AT], &set[SPACE_AT + 1..]);
        let runes: Option<Vec<u8>> = before.iter().chain(after).map(rune).collect();
        runes
            .filter(|runes| ADDRESS_RUNES.contains(&runes.len()))
            .map(Self)
    }

    /// Its runes, as indices in `hall::RUNES`.
    pub fn runes(&self) -> &[u8] {
        &self.0
    }

    /// Whether it is a World Gate's own code, which is taken: copying one
    /// does nothing (owner).
    pub fn is_world_gates(&self) -> bool {
        let code: Result<[u8; CODE_LENGTH], _> = self.0.as_slice().try_into();
        code.is_ok_and(|code| GateCode(code).place().is_some())
    }
}
