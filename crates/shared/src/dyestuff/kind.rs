//! `Dyestuff`: the dyestuffs only bought, each with its colour and mordant.

use serde::{Deserialize, Serialize};

use super::{Dyeing, Mordant};
use crate::herb::Rgb;

/// A dyestuff bought rather than grown (a TODO grows or gathers them later).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Dyestuff {
    /// Dried scale insects of the kermes oak: crimson.
    Kermes,
    /// A cake of indigo from Indigofera leaves: deep blue.
    Indigo,
    /// Dyers' lichens: purple.
    Orchil,
    /// Murex snails' dye, the rarest purple.
    MurexPurple,
    /// Oak galls, with iron for black.
    OakGalls,
    /// Safflower petals: red, or yellow.
    Safflower,
    /// Dried cochineal insects: crimson.
    Cochineal,
}

/// One row: key, name, grams an item, colour, mordant, fine units a kilogram,
/// how often a shop has it.
struct Row {
    key: &'static str,
    name: &'static str,
    grams: u32,
    colour: Rgb,
    mordant: Mordant,
    per_kg: u64,
    often: u64,
}

/// Colours, grams and prices are Claude's first guesses; mordants are the
/// research's (none for indigo, orchil, murex and safflower).
const ROWS: [Row; 7] = [
    row(
        "kermes",
        "Kermes",
        50,
        Rgb(178, 24, 52),
        Mordant::Alum,
        60_000,
        10,
    ),
    row(
        "indigo",
        "Indigo",
        50,
        Rgb(32, 48, 120),
        Mordant::None,
        40_000,
        20,
    ),
    row(
        "orchil",
        "Orchil",
        100,
        Rgb(128, 48, 128),
        Mordant::None,
        15_000,
        10,
    ),
    // 12,000 snails for 1.4 g: a pinch, dearer than gold.
    row(
        "murex_purple",
        "Murex Purple",
        1,
        Rgb(96, 20, 88),
        Mordant::None,
        50_000_000,
        2,
    ),
    row(
        "oak_galls",
        "Oak Galls",
        100,
        Rgb(40, 40, 46),
        Mordant::Iron,
        4_000,
        20,
    ),
    row(
        "safflower",
        "Safflower",
        50,
        Rgb(222, 84, 80),
        Mordant::None,
        10_000,
        15,
    ),
    row(
        "cochineal",
        "Cochineal",
        50,
        Rgb(196, 20, 68),
        Mordant::Alum,
        80_000,
        5,
    ),
];

const fn row(
    key: &'static str,
    name: &'static str,
    grams: u32,
    colour: Rgb,
    mordant: Mordant,
    per_kg: u64,
    often: u64,
) -> Row {
    Row {
        key,
        name,
        grams,
        colour,
        mordant,
        per_kg,
        often,
    }
}

impl Dyestuff {
    pub const ALL: [Self; 7] = [
        Self::Kermes,
        Self::Indigo,
        Self::Orchil,
        Self::MurexPurple,
        Self::OakGalls,
        Self::Safflower,
        Self::Cochineal,
    ];

    fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// Its key ("murex_purple").
    pub fn key(self) -> &'static str {
        self.row().key
    }

    /// The dyestuff with this key, if any.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|dyestuff| dyestuff.key() == key)
    }

    /// What it is called ("Murex Purple").
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// What one item of it weighs.
    pub fn grams(self) -> u32 {
        self.row().grams
    }

    /// The colour it dyes and the mordant it wants.
    pub fn dyeing(self) -> Dyeing {
        Dyeing {
            colour: self.row().colour,
            mordant: self.row().mordant,
        }
    }

    /// What a kilogram is worth in fine units (`shared::value`).
    pub fn per_kg(self) -> u64 {
        self.row().per_kg
    }

    /// How often a shop has it among the dyestuffs.
    pub fn often(self) -> u64 {
        self.row().often
    }
}
