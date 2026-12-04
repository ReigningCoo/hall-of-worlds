//! Jewellery's blanks (jewellery plan, "Processes"): what metal is cast and
//! shaped into before a ring or necklace is finished from a design: a Ring
//! Blank (a sized band), a Chain, a Torc Blank, a Mount (a pendant's or
//! amulet's) and a Charm. Each is a work piece (`craft::WorkForm::jewel`).

use serde::{Deserialize, Serialize};

use super::Tool;
use crate::item::ItemKind;
use crate::item_form::{OrnamentKind, StrandKind};

/// One blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Blank {
    RingBlank,
    Chain,
    TorcBlank,
    Mount,
    Charm,
    // New blanks go at the end: saves keep one by its place.
}

use Tool::*;

impl Blank {
    pub const ALL: [Self; 5] = [
        Self::RingBlank,
        Self::Chain,
        Self::TorcBlank,
        Self::Mount,
        Self::Charm,
    ];

    /// "Ring Blank", "Chain", ... for names ("Gold Chain").
    pub fn word(self) -> &'static str {
        match self {
            Self::RingBlank => "Ring Blank",
            Self::Chain => "Chain",
            Self::TorcBlank => "Torc Blank",
            Self::Mount => "Mount",
            Self::Charm => "Charm",
        }
    }

    /// What it is finished into.
    pub fn becomes(self) -> ItemKind {
        match self {
            Self::RingBlank => ItemKind::Ring,
            _ => ItemKind::Necklace,
        }
    }

    /// The tools casting it must use, the Crucible first (Claude's reading of
    /// the plan: a band sized on the Hammer's mandrel, a chain drawn and
    /// linked, a torc's bar hammered, a mount or charm cast).
    pub fn must(self) -> &'static [Tool] {
        match self {
            Self::RingBlank | Self::TorcBlank => &[Crucible, Hammer],
            Self::Chain => &[Crucible, DrawPlate, Pliers],
            Self::Mount | Self::Charm => &[Crucible],
        }
    }

    /// The tools its casting may use besides.
    pub fn may(self) -> &'static [Tool] {
        match self {
            Self::RingBlank => &[DrawPlate, Pliers, Blowpipe, Graver],
            Self::Chain => &[Blowpipe],
            Self::TorcBlank => &[DrawPlate, Pliers, Graver],
            Self::Mount => &[Hammer, Graver, Blowpipe],
            Self::Charm => &[Hammer, Graver],
        }
    }

    /// Whether its casting (or work on it after) may use `tool`.
    pub fn takes(self, tool: Tool) -> bool {
        self.must().contains(&tool) || self.may().contains(&tool)
    }

    /// The strand it is, for a chain or torc.
    pub fn strand(self) -> Option<StrandKind> {
        match self {
            Self::Chain => Some(StrandKind::Chain),
            Self::TorcBlank => Some(StrandKind::Torc),
            _ => None,
        }
    }

    /// The blank a necklace's strand is made from: none for a cord, bought or
    /// Leatherwork's.
    pub fn of_strand(strand: StrandKind) -> Option<Self> {
        match strand {
            StrandKind::Chain => Some(Self::Chain),
            StrandKind::Torc => Some(Self::TorcBlank),
            StrandKind::Cord => None,
        }
    }

    /// The blank an ornament hangs from: a mount for a pendant or amulet, a
    /// charm; none for stations (soldered onto the chain) or nothing.
    pub fn of_ornament(ornament: OrnamentKind) -> Option<Self> {
        match ornament {
            OrnamentKind::Pendant | OrnamentKind::Amulet => Some(Self::Mount),
            OrnamentKind::Charm => Some(Self::Charm),
            OrnamentKind::None | OrnamentKind::Stations => None,
        }
    }
}
