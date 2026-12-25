//! A fermented drink as a liquid (`potion::Liquid::Drink`, drinks plan PR 6):
//! what it was made from, how strong and sweet it is, its quality, and how
//! much vinegar has been added to it and what that does; and what it turns
//! into, vinegar (`Liquid::Vinegar` of its base).

use serde::{Deserialize, Serialize};

use crate::item::Quality;
use crate::potion::Liquid;

use super::{Base, Fermented, Sweetness};

/// A drink in a cask, vessel or bottle.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Drink {
    pub base: Base,
    /// Tenths of a percent of alcohol.
    pub strength: u32,
    pub sweetness: Sweetness,
    /// Its quality now: as fermented, then aged in a sealed cask, less what
    /// vinegar poured in took.
    pub quality: Quality,
    /// How much of it is vinegar added, in thousandths (`vinegar_share`):
    /// it turns sooner (`best_before_secs`).
    pub vinegar: u32,
}

/// Vinegar up to this share of a drink, in thousandths, isn't tasted (owner).
pub const VINEGAR_UNTASTED: u32 = 100;

/// Each further share of vinegar costing a quality step, in thousandths
/// (owner).
pub const VINEGAR_A_STEP: u32 = 250;

/// From this share, in thousandths, it is all vinegar (owner).
pub const VINEGAR_WHOLLY: u32 = 500;

/// The quality steps a drink loses to this share of vinegar (thousandths):
/// none up to `VINEGAR_UNTASTED`, one past it, and one more for each further
/// `VINEGAR_A_STEP`.
pub fn vinegar_steps(share: u32) -> u32 {
    match share.checked_sub(VINEGAR_UNTASTED) {
        None | Some(0) => 0,
        Some(past) => 1 + past / VINEGAR_A_STEP,
    }
}

impl Drink {
    /// What `base` fermented into, at `quality`, with no vinegar.
    pub fn new(base: Base, fermented: &Fermented, quality: Quality) -> Self {
        Self {
            base,
            strength: fermented.strength,
            sweetness: fermented.sweetness,
            quality,
            vinegar: 0,
        }
    }

    /// "Cider", "Plum Wine", "Ale".
    pub fn name(&self) -> String {
        self.base.name()
    }

    /// Its strength in words: "5.8%".
    pub fn strength_words(&self) -> String {
        format!("{}.{}%", self.strength / 10, self.strength % 10)
    }

    /// What `ml` of it becomes with `vinegar_ml` of vinegar poured in (owner):
    /// the same drink up to `VINEGAR_UNTASTED` of the mix, poorer past it
    /// (`vinegar_steps`), and vinegar from `VINEGAR_WHOLLY` or once it would
    /// be poorer than Poor. What earlier pours cost isn't taken again.
    pub fn with_vinegar(self, ml: u32, vinegar_ml: u32) -> Liquid {
        let had = (u64::from(self.vinegar) * u64::from(ml)).div_ceil(1000);
        let total = u64::from(ml) + u64::from(vinegar_ml);
        let share = ((had + u64::from(vinegar_ml)) * 1000).div_ceil(total.max(1));
        let vinegar = share.min(1000) as u32;
        let steps = vinegar_steps(vinegar).saturating_sub(vinegar_steps(self.vinegar));
        let at = Quality::ALL.iter().position(|&it| it == self.quality);
        let left = at.unwrap_or(0).checked_sub(steps as usize);
        match left {
            Some(at) if vinegar < VINEGAR_WHOLLY => Liquid::Drink(Box::new(Self {
                vinegar,
                quality: Quality::ALL[at],
                ..self
            })),
            _ => Liquid::Vinegar(Box::new(self.base)),
        }
    }
}

impl Base {
    /// What its vinegar is called: "Cider Vinegar", "Wine Vinegar" (any
    /// fruit's), "Malt Vinegar" (any grain's).
    pub fn vinegar_name(&self) -> &'static str {
        match self.kind() {
            super::DrinkKind::Cider => "Cider Vinegar",
            super::DrinkKind::Ale => "Malt Vinegar",
            _ => "Wine Vinegar",
        }
    }
}
