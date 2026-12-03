//! What armour's Fit step joins it with (smithing plan PRs 8 and 9): plate
//! (from a sheet) strapped with Leatherwork's Straps and riveted; scale armour's scales
//! riveted to a backing of leather or cloth; lamellae laced with leather;
//! ring mail's rings sewn onto leather (owner: scales with leather or cloth
//! at Fit; Claude's reading for lamellar and ring mail). Mail itself is
//! woven whole and needs no Fit. Each by the piece's weight (`fitting_use`).

use super::{Blank, StrapUse};
use crate::armour::Construction;
use crate::armour::torso::{Backing, TorsoPart};
use crate::craft::Draft;
use crate::item::Item;
use crate::item_form::ItemForm;

/// What Fit joins a piece of armour with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitting {
    /// Plate: Leatherwork's Strap parts and rivets.
    Straps,
    /// Scale armour: a backing of leather or cloth, the scales riveted on.
    Backing,
    /// Lamellar: lamellae laced together with leather.
    Lacing,
    /// Ring mail: rings sewn flat onto leather.
    Sewn,
}

/// One fitting's rates: a rivet a so many grams of armour (none when 0) and
/// at least so many; leather (or cloth) in grams a kilogram, at least so
/// many grams. Claude's first guesses, for the owner to tune.
struct Rates {
    grams_a_rivet: u32,
    least_rivets: u32,
    grams_a_kg: u32,
    least_grams: u32,
}

impl Fitting {
    /// What `draft` is fitted with at Fit, if anything.
    pub fn of(draft: &Draft) -> Option<Self> {
        match (Blank::for_draft(draft)?, draft.request.construction?) {
            (Blank::Sheet, _) => Some(Self::Straps),
            (Blank::Scale, Construction::Lamellar) => Some(Self::Lacing),
            (Blank::Scale, _) => Some(Self::Backing),
            (Blank::Rings, Construction::RingMail) => Some(Self::Sewn),
            _ => None,
        }
    }

    /// Whether it takes rivets.
    pub fn riveted(self) -> bool {
        matches!(self, Self::Straps | Self::Backing)
    }

    /// Whether cloth may stand for its leather (a scale coat's backing).
    pub fn takes_cloth(self) -> bool {
        self == Self::Backing
    }

    fn rates(self) -> Rates {
        let rates = |grams_a_rivet, least_rivets, grams_a_kg, least_grams| Rates {
            grams_a_rivet,
            least_rivets,
            grams_a_kg,
            least_grams,
        };
        match self {
            // Plate's straps are counted parts (`strap_use`).
            Self::Straps => rates(super::GRAMS_A_RIVET, super::LEAST_RIVETS, 0, 0),
            // A 10 kg scale coat 100 rivets and 1.5 kg of backing.
            Self::Backing => rates(100, 4, 150, 30),
            // A 7 kg lamellar coat 420 g of laces.
            Self::Lacing => rates(0, 0, 60, 20),
            // A 6 kg ring mail coat 1.8 kg of leather.
            Self::Sewn => rates(0, 0, 300, 50),
        }
    }
}

/// What fitting `item` takes, by its weight.
pub fn fitting_use(item: &Item, fitting: Fitting) -> StrapUse {
    if fitting == Fitting::Straps {
        return super::strap_use(item);
    }
    let grams = item.own_weight();
    let rates = fitting.rates();
    let rivets = match rates.grams_a_rivet {
        0 => 0,
        each => grams.div_ceil(each).max(rates.least_rivets),
    };
    StrapUse {
        rivets,
        leather: (grams * rates.grams_a_kg / 1000).max(rates.least_grams),
        straps: 0,
    }
}

/// Gives a scale torso piece (or a set's torso) the backing Fit was given:
/// `false` when its grid doesn't allow it (a Classical coat on leather);
/// `true` and nothing changed for anything with no backing of its own.
pub fn backed(item: &mut Item, backing: Backing) -> bool {
    let torso = match &mut item.form {
        Some(ItemForm::Torso(torso)) => torso,
        Some(ItemForm::Set(set)) => &mut set.torso,
        _ => return true,
    };
    if !matches!(torso.body, crate::armour::torso::TorsoBody::Scale { .. }) {
        return true;
    }
    torso.adopt(TorsoPart::Backing(backing))
}
