//! Coating an item with a paste: the checks both sides make, and the change.

use crate::id::Id;
use crate::item::{Inventory, Item, Quality};
use crate::potion::{Contents, Dose};

use super::Coating;
use super::coatable::{coatable, hits_for, pieces_a_coating};

/// Why a paste can't coat something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoatRefused {
    /// The paste or the thing to coat isn't carried.
    NotCarried,
    /// What is spread isn't a paste.
    NotPaste,
    /// The paste holds nothing harmful.
    NotPoison,
    /// It harms by no edge or point.
    NotCoatable,
    /// A larger stack than one paste covers (`pieces_a_coating`).
    TooMany,
}

impl CoatRefused {
    /// What the player is told, in English.
    pub fn words(self) -> &'static str {
        match self {
            Self::NotCarried => "Not carried.",
            Self::NotPaste => "Only a paste can coat a weapon.",
            Self::NotPoison => "This paste holds no poison.",
            Self::NotCoatable => "Only an edge or a point can be coated.",
            Self::TooMany => "Too many to coat with one paste: split them first.",
        }
    }
}

/// What coating did: the coated item's id and the coating it now has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coated {
    pub item: Id,
    pub coating: Coating,
}

/// A paste's poison: its harmful doses alone, and its quality. Refused for
/// anything but a paste, or one holding nothing harmful.
pub fn poison_of(paste: &Item) -> Result<(Contents, Quality), CoatRefused> {
    let form = paste.top().paste().ok_or(CoatRefused::NotPaste)?;
    let harmful = form.contents.doses().iter().filter(|dose| dose.step < 0);
    let contents = Contents::new(harmful.copied().collect::<Vec<Dose>>());
    if contents.is_empty() {
        return Err(CoatRefused::NotPoison);
    }
    Ok((contents, paste.top().quality.unwrap_or(Quality::Common)))
}

impl Inventory {
    /// Whether carried paste stack `paste` could coat carried `target`, and
    /// the coating it would get: a new coating takes the place of an old one.
    pub fn check_coat(&self, paste: Id, target: Id) -> Result<Coated, CoatRefused> {
        let paste_item = self.find(paste).ok_or(CoatRefused::NotCarried)?;
        let item = self.find(target).ok_or(CoatRefused::NotCarried)?;
        let (contents, quality) = poison_of(paste_item)?;
        if !coatable(item) {
            return Err(CoatRefused::NotCoatable);
        }
        if item.count() > pieces_a_coating(item) {
            return Err(CoatRefused::TooMany);
        }
        let coating = Coating {
            contents,
            quality,
            hits: hits_for(item),
        };
        Ok(Coated {
            item: target,
            coating,
        })
    }

    /// Coats `target` with one of stack `paste`, used up (as `check_coat`).
    /// `new_id` names the rest of a counted paste stack's split.
    pub fn coat(
        &mut self,
        paste: Id,
        target: Id,
        new_id: &mut impl FnMut() -> Id,
    ) -> Result<Coated, CoatRefused> {
        let coated = self.check_coat(paste, target)?;
        self.take_one(paste, new_id)
            .ok_or(CoatRefused::NotCarried)?;
        let item = self.find_mut(target).ok_or(CoatRefused::NotCarried)?;
        item.coating = Some(coated.coating.clone());
        for one in &mut item.above {
            one.coating = Some(coated.coating.clone());
        }
        Ok(coated)
    }
}
