//! One jewellery process as the client asks it (jewellery plan PR 2): its
//! steps in two rows, what goes into each row, the cut stones the Burnisher
//! sets, the Lap's abrasive and cut, a potion for the last Burnisher, and the
//! place's heat. Three kinds (`JewelJob`): a rough gem cut at the Lap; a ring
//! or necklace whose gems the Burnisher alone takes out and sets again; or a
//! design made, its blanks cast and shaped, perhaps finished.

use super::{Blank, Cutting, JewelStep, Parts, Tool};
use crate::craft::{Draft, Quench};
use crate::creature::{CreatureKind, Size};
use crate::item::Item;
use crate::item_form::{Cut, Refused};
use crate::material::Material;

/// What heat is to hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heat {
    /// A lit Jeweller's Bench's furnace or a forge: the Crucible and
    /// Blowpipe.
    pub furnace: bool,
    /// Any flame (a hearth, a campfire, the above): the Blowpipe.
    pub flame: bool,
}

impl Heat {
    /// Whether `tool` can be worked here.
    pub fn serves(self, tool: Tool) -> bool {
        match tool {
            Tool::Crucible => self.furnace,
            Tool::Blowpipe => self.furnace || self.flame,
            _ => true,
        }
    }
}

/// Everything about one process.
#[derive(Clone, Debug)]
pub struct JewelWork<'a> {
    /// The design made; none to cut a gem or reset one.
    pub draft: Option<&'a Draft>,
    pub steps: &'a [JewelStep],
    /// The top row's piece: an ingot, a blank, a leather cord, a rough gem,
    /// a ring or necklace.
    pub top: Option<&'a Item>,
    /// The bottom row's: an ingot or a mount or charm.
    pub bottom: Option<&'a Item>,
    /// Cut stones for the Burnisher to set.
    pub gems: &'a [&'a Item],
    /// The Lap's abrasive stock, and the cut it gives.
    pub abrasive: Option<&'a Item>,
    pub cut: Option<Cut>,
    /// A bottle for the last Burnisher step: a potion's weak lasting bonus.
    pub potion: Option<Quench>,
    pub heat: Heat,
    /// At a Jeweller's Bench or Lapidary Wheel (better work).
    pub bench: bool,
    /// At a Lapidary Wheel, whose Lap it is.
    pub lapidary: bool,
    /// Who works: what is worn is made to fit them unless its size is asked.
    pub wearer: CreatureKind,
}

/// What a row does in a making.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// Nothing in it.
    Empty,
    /// An ingot cast into this blank.
    Cast(Blank),
    /// A blank made before, worked on or finished.
    Blank(Blank),
    /// A leather cord for a necklace's strand.
    Cord,
}

/// What a checked process does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JewelJob {
    /// A rough gem cut at the Lap.
    Cut {
        stone: Material,
        size: Size,
        cut: Cut,
        cutting: Cutting,
        abrasive: Material,
        /// Abrasive used up.
        grams: u32,
    },
    /// Every gem of a ring or necklace taken out, then the gems given set.
    Reset,
    /// A design made: its rows, its metal, and whether it is finished (else
    /// each row gives its blank).
    Make {
        parts: Parts,
        top: Lane,
        bottom: Lane,
        metal: Material,
        finishing: bool,
    },
}

/// Why a process can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JewelRefused {
    NoSteps,
    /// Making needs a design.
    NeedsDesign,
    /// Jewellery doesn't make that kind.
    NotMade,
    /// The design asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// A bottom step after the join, a second join, or a join with nothing
    /// to join.
    Rows,
    /// The Lap is a Lapidary Wheel's.
    NeedsLapidary,
    NoHeat(Tool),
    /// Nothing in the top row, or something it can't take.
    Top,
    /// Something the bottom row can't take, or none it needs.
    Bottom,
    /// A tool the process needs that isn't in its row.
    MissingTool(Tool),
    /// A tool that has nothing to do where it stands.
    NotHere(Tool),
    /// A pattern-welded ingot, which can't be cast as one metal.
    Patterned,
    /// A ready blank worked again, not finished, with a tool it has had.
    Reworked(Tool),
    /// Casting starts at the Crucible.
    CrucibleFirst,
    /// No abrasive, too little, or not abrasive stock.
    Abrasive,
    /// The abrasive is softer than the stone.
    TooHard,
    /// No cut, or uncut, asked of the Lap.
    NoCut,
    /// Finishing without a part the design needs.
    MissingPart,
    /// The rows' metals differ.
    MixedMetals,
    /// An ingot too small for its blank.
    TooLittleMetal,
    /// The gem at this place isn't a cut stone.
    NotCut(usize),
    /// More gems than settings, or gems with nothing to set them in.
    TooManyGems,
    /// A potion only at the last Burnisher; never anything but a potion.
    Potion,
    /// What the design keeps to can't be made (`item_form::Refused`).
    Request(Refused),
}
