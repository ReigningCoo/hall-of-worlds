//! `Family`: the families of ranged weapon, and the kind of item each is.

use serde::{Deserialize, Serialize};

use crate::item::ItemKind;

/// The groups of ranged weapon, each made as its own kind of item. Thrown
/// blades (javelins, throwing knives and axes) are blades (`thrown_blade`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Family {
    Bow,
    Crossbow,
    /// Slings and staff slings.
    Sling,
    /// Thrown darts, plumbatae, shuriken, chakrams, throwing irons.
    Dart,
    /// Throwing sticks that don't come back (the kylie, the valari); throwing
    /// clubs are blunt clubs, thrown too (`thrown_blunt`).
    Club,
    /// Boomerangs, which come back to be caught.
    Boomerang,
    Bolas,
    Net,
    Lasso,
    Blowgun,
    SpearThrower,
}

impl Family {
    pub const ALL: [Self; 11] = [
        Self::Bow,
        Self::Crossbow,
        Self::Sling,
        Self::Dart,
        Self::Club,
        Self::Boomerang,
        Self::Bolas,
        Self::Net,
        Self::Lasso,
        Self::Blowgun,
        Self::SpearThrower,
    ];

    /// The kind of item this family is made as.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Bow => ItemKind::Bow,
            Self::Crossbow => ItemKind::Crossbow,
            Self::Sling => ItemKind::Sling,
            Self::Dart => ItemKind::ThrowingDart,
            Self::Club => ItemKind::ThrowingClub,
            Self::Boomerang => ItemKind::Boomerang,
            Self::Bolas => ItemKind::Bolas,
            Self::Net => ItemKind::ThrowingNet,
            Self::Lasso => ItemKind::Lasso,
            Self::Blowgun => ItemKind::Blowgun,
            Self::SpearThrower => ItemKind::SpearThrower,
        }
    }

    /// Whether it has a draw weight: bows and crossbows.
    pub const fn draws(self) -> bool {
        matches!(self, Self::Bow | Self::Crossbow)
    }
}
