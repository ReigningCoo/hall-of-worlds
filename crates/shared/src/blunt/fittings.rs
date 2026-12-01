//! `Fitting` and `Fittings`: what may be fitted to a haft, kept as a set.

use serde::{Deserialize, Serialize};

/// One thing fitted to a haft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fitting {
    /// Strips of iron down the haft from the head.
    Langets,
    /// Iron bands round the haft.
    Bands,
    /// A metal cap on the end.
    Ferrule,
    ButtSpike,
    /// A disc guarding the hand.
    Rondel,
    /// A lanyard or wrist strap.
    Strap,
    /// A wrapped or fluted grip.
    Grip,
    /// A hook to hang it from a belt or saddle.
    Hook,
    /// A basket hilt, as a singlestick's.
    Basket,
    /// A whip handle's keeper, joining the lash.
    Keeper,
}

impl Fitting {
    pub const ALL: [Self; 10] = [
        Self::Langets,
        Self::Bands,
        Self::Ferrule,
        Self::ButtSpike,
        Self::Rondel,
        Self::Strap,
        Self::Grip,
        Self::Hook,
        Self::Basket,
        Self::Keeper,
    ];

    const fn bit(self) -> u16 {
        1 << self as u16
    }

    /// What it adds to a weapon's weight, in grams: first guesses.
    pub(super) const fn grams(self) -> u32 {
        match self {
            Self::Langets => 150,
            Self::Bands | Self::ButtSpike | Self::Basket => 80,
            Self::Rondel => 60,
            Self::Ferrule => 40,
            Self::Hook => 30,
            Self::Grip => 20,
            Self::Strap | Self::Keeper => 10,
        }
    }
}

/// Every fitting a weapon has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Fittings(u16);

impl Fittings {
    pub const NONE: Self = Self(0);

    pub fn has(self, fitting: Fitting) -> bool {
        self.0 & fitting.bit() != 0
    }

    pub fn with(self, fitting: Fitting) -> Self {
        Self(self.0 | fitting.bit())
    }

    /// Each fitting it has, in `Fitting::ALL`'s order.
    pub fn iter(self) -> impl Iterator<Item = Fitting> {
        Fitting::ALL
            .into_iter()
            .filter(move |&fitting| self.has(fitting))
    }
}
