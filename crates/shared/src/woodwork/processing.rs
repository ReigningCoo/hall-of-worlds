//! Processing (owner, woodwork plan): a single step turning a log or a
//! blank into wood stock, without a draft. Log → Saw → Boards (about 60%,
//! more by Sawing); Log → Froe → Staves or Billets (riven); a Stave or Billet
//! → Drawknife → Shafts. Green wood rives and shaves better. What is lost
//! comes back as kindling of the wood. Yields are Claude's first guesses.

use super::{Blank, Tool, WoodCut, new_wood_piece, offcuts, piece_grams, wood_of};
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};

/// What one processing step does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Processing {
    /// A log sawn into Boards.
    Saw,
    /// A log riven into Staves or Billets.
    Rive(Blank),
    /// A Stave or Billet shaved into Shafts.
    Shave,
}

/// Why a tool can't process what is in its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessRefused {
    /// That tool processes nothing (it makes things from a draft).
    NotProcessing,
    /// It isn't something that tool processes.
    WrongInput,
}

/// Extra yield, in percent, for riving or shaving green wood.
pub const GREEN_PERCENT: u32 = 5;

/// What `tool` would do to `input`; a Froe rives into `rive_into` (a Stave
/// or a Billet, else a Stave).
pub fn processing(
    tool: Tool,
    input: &Item,
    rive_into: Blank,
) -> Result<Processing, ProcessRefused> {
    let cut = input.wood_cut().map(|cut| cut.blank);
    match (tool, input.log().is_some(), cut) {
        (Tool::Saw, true, _) => Ok(Processing::Saw),
        (Tool::Froe, true, _) => Ok(Processing::Rive(match rive_into {
            Blank::Billet => Blank::Billet,
            _ => Blank::Stave,
        })),
        (Tool::Drawknife, _, Some(Blank::Stave | Blank::Billet)) => Ok(Processing::Shave),
        (Tool::Saw | Tool::Froe | Tool::Drawknife, _, _) => Err(ProcessRefused::WrongInput),
        _ => Err(ProcessRefused::NotProcessing),
    }
}

impl Processing {
    /// The cut it makes.
    pub fn makes(self) -> Blank {
        match self {
            Self::Saw => Blank::Board,
            Self::Rive(blank) => blank,
            Self::Shave => Blank::Shaft,
        }
    }

    /// The share of the wood kept, in percent, by the ∛ of the tool's
    /// sub-skill (0 to 4): sawing 60 + 5 a root, riving Staves 50, Billets
    /// 60, shaving 60, green wood riven or shaved 5 more.
    pub fn yield_percent(self, root: u32, green: bool) -> u32 {
        let base = match self {
            Self::Saw | Self::Rive(Blank::Billet) | Self::Shave => 60,
            Self::Rive(_) => 50,
        };
        let green = match (self, green) {
            (Self::Rive(_) | Self::Shave, true) => GREEN_PERCENT,
            _ => 0,
        };
        base + 5 * root.min(4) + green
    }
}

/// What a processing step gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Processed {
    pub pieces: Vec<Item>,
    /// The offcuts, if a whole kilogram or more.
    pub kindling: Option<Item>,
}

/// `input` processed by a crafter whose tool's sub-skill has ∛ `root`, on
/// game day `today`: the pieces (keeping the input's green day and quality,
/// Common for a log) and the kindling. `None` if it isn't wood.
pub fn process(
    processing: Processing,
    input: &Item,
    root: u32,
    today: u64,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Option<Processed> {
    let wood = wood_of(input)?;
    let grams = input.own_weight();
    let green = input.is_green_wood(today);
    let kept = grams * processing.yield_percent(root, green) / 100;
    let green_day = match (input.log(), input.wood_cut()) {
        (Some(log), _) => log.green_day,
        (None, cut) => cut.and_then(|cut| cut.green_day),
    };
    let cut = WoodCut {
        blank: processing.makes(),
        green_day: green_day.filter(|_| green),
    };
    let quality = input.quality.unwrap_or(Quality::Common);
    let weights = piece_grams(cut.blank, kept);
    let pieces: Vec<Item> = (weights.iter())
        .map(|&piece| new_wood_piece(wood, cut, piece, quality, new_id(), made_at))
        .collect();
    let lost = grams - weights.iter().sum::<u32>();
    let kindling = offcuts(wood, lost, made_at, new_id);
    Some(Processed { pieces, kindling })
}
