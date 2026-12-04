//! What tailoring has done to a piece of stock (tailoring plan PR 3), kept
//! on its form (`stock::StockForm::textile`): raw fibre carded or combed
//! (or the tow combing leaves), thread's grade and whether it is plied,
//! the colour it was dyed, and cloth's pattern, lawn or net, narrow width
//! and fulling. None for shop stock and older saves: undyed, wide cloth,
//! medium singles.

use serde::{Deserialize, Serialize};

use crate::clothing::Pattern;
use crate::herb::Rgb;
use crate::underclothes::Cloth;

/// How raw fibre was readied for the Spindle by the Cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Prep {
    /// Carded: fibres crossed into a soft roll, for woollen yarn.
    Carded,
    /// Combed: the long fibres laid straight, for fine worsted or linen.
    Combed,
    /// The short fibres combing leaves: coarse thread only.
    Tow,
}

/// How fine thread was spun (by Spinning, the fibre and how it was
/// readied).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Grade {
    Coarse,
    Medium,
    Fine,
}

/// What tailoring has done to a piece.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Textile {
    /// Raw fibre: carded, combed or tow.
    #[serde(default)]
    pub prep: Option<Prep>,
    /// Thread: its grade (none is Medium).
    #[serde(default)]
    pub grade: Option<Grade>,
    /// Thread: two singles twisted together.
    #[serde(default)]
    pub plied: bool,
    /// Dyed this colour; none for the fibre's own.
    #[serde(default)]
    pub colour: Option<Rgb>,
    /// Cloth: a second colour, woven in from a second thread.
    #[serde(default)]
    pub contrast: Option<Rgb>,
    /// Cloth: its woven pattern (none is plain).
    #[serde(default)]
    pub pattern: Option<Pattern>,
    /// Cloth: lawn or net instead of plain (for underclothes).
    #[serde(default)]
    pub cloth: Option<Cloth>,
    /// Cloth: a narrow band from a Band Loom (belts, bands and trims only).
    #[serde(default)]
    pub narrow: bool,
    /// Cloth: fulled in the Vat (wool only), thicker and closer.
    #[serde(default)]
    pub fulled: bool,
}

impl Textile {
    /// Thread's grade, Medium when none was kept.
    pub fn grade(&self) -> Grade {
        self.grade.unwrap_or(Grade::Medium)
    }

    /// The words it puts before a piece's name, in order: "Crimson",
    /// "Striped", "Fine", "Plied", "Combed", "Fulled", "Lawn".
    pub fn words(&self) -> Vec<&'static str> {
        let mut words = Vec::new();
        if let Some(colour) = self.colour {
            words.push(crate::dye::colour_name(colour));
        }
        match self.pattern {
            Some(Pattern::Striped) => words.push("Striped"),
            Some(Pattern::Checked) => words.push("Checked"),
            Some(Pattern::Tartan) => words.push("Tartan"),
            Some(Pattern::Plain) | None => {}
        }
        match self.grade {
            Some(Grade::Fine) => words.push("Fine"),
            Some(Grade::Coarse) => words.push("Coarse"),
            Some(Grade::Medium) | None => {}
        }
        if self.plied {
            words.push("Plied");
        }
        match self.prep {
            Some(Prep::Carded) => words.push("Carded"),
            Some(Prep::Combed) => words.push("Combed"),
            Some(Prep::Tow) => words.push("Tow of"),
            None => {}
        }
        if self.fulled {
            words.push("Fulled");
        }
        match self.cloth {
            Some(Cloth::Lawn) => words.push("Lawn"),
            Some(Cloth::Net) => words.push("Net"),
            Some(Cloth::Plain) | None => {}
        }
        words
    }
}
