//! Natural venom (Bestiary plan PR 10, owner 2026-12-13: reusing the coating
//! wound rules): a poison some creatures carry in a bite or a sting, fixed
//! for each (which creature has which is `creature`'s, `CreatureKind::venom`;
//! `combat::Natural::venom` asks it). It gets in exactly as a coating does
//! (`enters`: a cut or stab that harmed) and does what a coating's wound does
//! (`wound`), never wiping off. First guesses, to balance by playing.

use serde::{Deserialize, Serialize};

use super::Coating;
use crate::herb::Stat;
use crate::item::Quality;
use crate::potion::{Contents, Dose};

/// A kind of natural venom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Venom {
    /// A red giant ant's sting: a burning ache, draining Health a little and
    /// lowering Strength and Agility for a while.
    Formic,
    /// A giant spider's bite (a drider's too): numbing, lowering Agility and
    /// Perception more than it drains.
    Spider,
    /// A giant scorpion's sting (a scorpion man's too): sharp pain draining
    /// Health quickly, weakening a little.
    Scorpion,
    /// A giant centipede's venom claws: a hot, swelling pain, draining Health
    /// and lowering Agility and Toughness.
    Centipede,
    /// A viper's bite (Bestiary plan PR 13): swelling and bleeding inside,
    /// draining Health hard and weakening.
    Viper,
}

impl Venom {
    /// Its harmful doses, as a paste's would be (`Coating::contents`).
    pub fn doses(self) -> Vec<Dose> {
        let dose = |stat, step| Dose { stat, step };
        match self {
            Venom::Formic => vec![
                dose(Stat::Health, -2),
                dose(Stat::Strength, -1),
                dose(Stat::Agility, -1),
            ],
            Venom::Spider => vec![
                dose(Stat::Health, -2),
                dose(Stat::Agility, -2),
                dose(Stat::Perception, -1),
            ],
            Venom::Scorpion => vec![
                dose(Stat::Health, -3),
                dose(Stat::Strength, -1),
                dose(Stat::Toughness, -1),
            ],
            Venom::Centipede => vec![
                dose(Stat::Health, -2),
                dose(Stat::Agility, -1),
                dose(Stat::Toughness, -1),
            ],
            Venom::Viper => vec![
                dose(Stat::Health, -3),
                dose(Stat::Strength, -1),
                dose(Stat::Toughness, -1),
            ],
        }
    }

    /// How strong it is: how long its weakening lasts, as a paste of this
    /// quality's would (`brewing::duration_ticks`).
    pub const fn quality(self) -> Quality {
        match self {
            Venom::Formic => Quality::Common,
            Venom::Spider | Venom::Scorpion => Quality::Uncommon,
            Venom::Centipede => Quality::Common,
            Venom::Viper => Quality::Uncommon,
        }
    }

    /// It as the poison in a wound (`wound`), with one hit: the one it is
    /// struck with, never used up.
    pub fn coating(self) -> Coating {
        Coating {
            contents: Contents::new(self.doses()),
            quality: self.quality(),
            hits: super::AMMO_HITS,
        }
    }
}
