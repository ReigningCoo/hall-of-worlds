//! `Family`: the families of blunt weapon, and the kind of item each is.

use serde::{Deserialize, Serialize};

use crate::item::ItemKind;
use crate::rng::Rng;

/// The groups of blunt weapon, each with its generic names and specific ones,
/// and each a kind of item with its own skill (blunt weapons plan PR 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Family {
    Club,
    Mace,
    /// War hammers and picks, the blunt polearms and hammers as tools.
    Hammer,
    Flail,
    /// Weights on chains or cords with no handle.
    Chain,
    Staff,
    /// Short sticks: batons, tonfa, jitte, sai, war fans.
    Stick,
    Whip,
    /// On the hand: knuckledusters and the cestus.
    Fist,
}

impl Family {
    pub const ALL: [Self; 9] = [
        Self::Club,
        Self::Mace,
        Self::Hammer,
        Self::Flail,
        Self::Chain,
        Self::Staff,
        Self::Stick,
        Self::Whip,
        Self::Fist,
    ];

    /// Smallest first, for `others`.
    const BY_SIZE: [Self; 9] = [
        Self::Fist,
        Self::Stick,
        Self::Club,
        Self::Mace,
        Self::Whip,
        Self::Flail,
        Self::Chain,
        Self::Hammer,
        Self::Staff,
    ];

    /// The kind of item this family is made as.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Club => ItemKind::Club,
            Self::Mace => ItemKind::Mace,
            Self::Hammer => ItemKind::Hammer,
            Self::Flail => ItemKind::Flail,
            Self::Chain => ItemKind::ChainWeapon,
            Self::Staff => ItemKind::Staff,
            Self::Stick => ItemKind::FightingStick,
            Self::Whip => ItemKind::Whip,
            Self::Fist => ItemKind::Knuckles,
        }
    }

    /// The other families to try if this one can't be made: first the smaller
    /// ones in any order, as those are likely to fit, then the larger, nearest
    /// first.
    pub(super) fn others(self, rng: &mut Rng) -> Vec<Self> {
        let place = Self::BY_SIZE.iter().position(|&family| family == self);
        let place = place.expect("every family is in BY_SIZE");
        let mut smaller: Vec<(Self, u64)> = Self::BY_SIZE[..place]
            .iter()
            .map(|&family| (family, 1))
            .collect();
        let mut others = Vec::new();
        while !smaller.is_empty() {
            let family = rng.pick_weighted(&smaller);
            smaller.retain(|&(other, _)| other != family);
            others.push(family);
        }
        others.extend_from_slice(&Self::BY_SIZE[place + 1..]);
        others
    }
}
