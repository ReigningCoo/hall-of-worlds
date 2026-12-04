//! Every value of rings' and necklaces' own options (jewellery plan PR 2),
//! in their types' order, for `choices` and the panels' dropdowns, with the
//! words a dropdown shows.

use super::necklace::{Link, NecklaceLength, OrnamentKind, StrandKind, Thickness, TorcEnd};
use super::ring::{BandWidth, Pattern, Profile};

impl Profile {
    pub const ALL: [Self; 5] = [
        Self::Domed,
        Self::Flat,
        Self::Knife,
        Self::Round,
        Self::Square,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Domed => "Domed",
            Self::Flat => "Flat",
            Self::Knife => "Knife-edge",
            Self::Round => "Round",
            Self::Square => "Square",
        }
    }
}

impl BandWidth {
    pub const ALL: [Self; 3] = [Self::Thin, Self::Medium, Self::Wide];

    pub fn name(self) -> &'static str {
        match self {
            Self::Thin => "Thin",
            Self::Medium => "Medium",
            Self::Wide => "Wide",
        }
    }
}

impl Pattern {
    pub const ALL: [Self; 4] = [Self::Engraved, Self::Hammered, Self::Plain, Self::Twisted];

    pub fn name(self) -> &'static str {
        match self {
            Self::Engraved => "Engraved",
            Self::Hammered => "Hammered",
            Self::Plain => "Plain",
            Self::Twisted => "Twisted",
        }
    }
}

impl StrandKind {
    pub const ALL: [Self; 3] = [Self::Cord, Self::Chain, Self::Torc];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cord => "Cord",
            Self::Chain => "Chain",
            Self::Torc => "Torc",
        }
    }
}

impl OrnamentKind {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Pendant,
        Self::Amulet,
        Self::Stations,
        Self::Charm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "No ornament",
            Self::Pendant => "Pendant",
            Self::Amulet => "Amulet",
            Self::Stations => "Stations",
            Self::Charm => "Charm",
        }
    }
}

impl NecklaceLength {
    pub const ALL: [Self; 4] = [Self::Choker, Self::Collarbone, Self::Chest, Self::Long];

    pub fn name(self) -> &'static str {
        match self {
            Self::Choker => "Choker",
            Self::Collarbone => "Collarbone",
            Self::Chest => "Chest",
            Self::Long => "Long",
        }
    }
}

impl Thickness {
    pub const ALL: [Self; 3] = [Self::Fine, Self::Medium, Self::Heavy];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fine => "Fine",
            Self::Medium => "Medium",
            Self::Heavy => "Heavy",
        }
    }
}

impl Link {
    pub const ALL: [Self; 4] = [Self::Cable, Self::Rope, Self::Box, Self::Snake];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cable => "Cable",
            Self::Rope => "Rope",
            Self::Box => "Box",
            Self::Snake => "Snake",
        }
    }
}

impl TorcEnd {
    pub const ALL: [Self; 5] = [
        Self::Plain,
        Self::Ball,
        Self::Buffer,
        Self::Scroll,
        Self::Beast,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "Plain ends",
            Self::Ball => "Ball ends",
            Self::Buffer => "Buffer ends",
            Self::Scroll => "Scroll ends",
            Self::Beast => "Beast heads",
        }
    }
}
