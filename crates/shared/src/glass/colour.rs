//! `GlassColour`: the colours glass stock comes in, by what went into the
//! melt (the research's colourants), with names, looks and worth.

use serde::{Deserialize, Serialize};

use crate::herb::Rgb;

/// A glass's colour. Saved by key in `StockForm::source`, so new ones can
/// go anywhere in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GlassColour {
    /// Forest glass of wood ash, green from the iron in the sand.
    Green,
    /// Soda glass cleared with manganese.
    Clear,
    /// Lead crystal: heavy, bright and clear.
    Crystal,
    /// Cobalt blue.
    Blue,
    /// Iron with sulphur: amber to brown.
    Amber,
    /// Manganese: amethyst purple.
    Purple,
    /// Copper: turquoise.
    Turquoise,
    /// Tin (and antimony): milk glass.
    OpaqueWhite,
    /// Gold in lead glass: the dearest red.
    Ruby,
}

/// One row: key, name, colour, alpha (0 clear to 255 opaque), worth as a
/// percentage of plain glass, how often shops have it.
struct Row {
    key: &'static str,
    name: &'static str,
    colour: Rgb,
    alpha: u8,
    value_percent: u64,
    often: u64,
}

/// Colours, worth and shops' odds are Claude's first guesses.
const ROWS: [Row; 9] = [
    row("green", "Green", Rgb(96, 140, 72), 150, 100, 40),
    row("clear", "Clear", Rgb(232, 240, 236), 70, 150, 25),
    row("crystal", "Crystal", Rgb(246, 248, 252), 50, 400, 5),
    row("blue", "Blue", Rgb(30, 60, 170), 170, 250, 8),
    row("amber", "Amber", Rgb(176, 104, 28), 170, 150, 10),
    row("purple", "Purple", Rgb(110, 40, 120), 170, 200, 5),
    row("turquoise", "Turquoise", Rgb(40, 170, 170), 190, 200, 4),
    row(
        "opaque_white",
        "Opaque White",
        Rgb(240, 240, 232),
        255,
        200,
        2,
    ),
    row("ruby", "Ruby", Rgb(170, 20, 40), 180, 1000, 1),
];

const fn row(
    key: &'static str,
    name: &'static str,
    colour: Rgb,
    alpha: u8,
    value_percent: u64,
    often: u64,
) -> Row {
    Row {
        key,
        name,
        colour,
        alpha,
        value_percent,
        often,
    }
}

impl GlassColour {
    pub const ALL: [Self; 9] = [
        Self::Green,
        Self::Clear,
        Self::Crystal,
        Self::Blue,
        Self::Amber,
        Self::Purple,
        Self::Turquoise,
        Self::OpaqueWhite,
        Self::Ruby,
    ];

    fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// Its key, as `StockForm::source` keeps it ("opaque_white").
    pub fn key(self) -> &'static str {
        self.row().key
    }

    /// The colour of a key, if it is one.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|colour| colour.key() == key)
    }

    /// Its name ("Opaque White").
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// Its colour, for pictures.
    pub fn colour(self) -> Rgb {
        self.row().colour
    }

    /// How see-through it is: 0 clear to 255 opaque.
    pub fn alpha(self) -> u8 {
        self.row().alpha
    }

    /// Its worth as a percentage of plain green glass.
    pub fn value_percent(self) -> u64 {
        self.row().value_percent
    }

    /// How often a glassworks has it, the plainest most.
    pub fn often(self) -> u64 {
        self.row().often
    }
}
