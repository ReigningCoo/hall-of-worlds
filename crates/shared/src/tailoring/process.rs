//! A process (tailoring plan PR 3): stock worked along a row of steps with
//! no design, fibre to thread to cloth, each step taking what the one
//! before gave: the Cards card or comb raw fibre (combing leaves tow), the
//! Spindle spins readied fibre into thread and a second Spindle plies it,
//! the Band Loom weaves thread into narrow cloth, and the Vat (heated)
//! dyes anything with Dye, fulls wool cloth or felts loose wool with water.
//! Cutting out and sewing need a design (`Making`).

use super::{ClothAsk, Tool};
use crate::item::{Item, Quality};
use crate::skill::Skills;
use crate::stock::StockForm;

/// One step: its tool and that tool's quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TailorStep {
    pub tool: Tool,
    pub quality: Option<Quality>,
}

/// Everything about one process.
#[derive(Clone, Debug)]
pub struct Process<'a> {
    pub steps: &'a [TailorStep],
    /// The pieces of fibre, thread or cloth going in, all at one stage (a
    /// loom's thread may differ in colour).
    pub inputs: &'a [&'a Item],
    /// The Cards comb rather than card.
    pub combed: bool,
    /// The loom's options.
    pub cloth: ClothAsk,
    /// Bottles of Dye for the Vat.
    pub dyes: &'a [&'a Item],
    /// A bottle of fresh water for the Vat: fulling or felting.
    pub water: bool,
    /// The Vat is heated (a lit fire or bench, as Cooking's Cauldron).
    pub heat: bool,
    /// At a bench (better work).
    pub bench: bool,
    /// At a Loom bench (tailoring plan PR 4): wide cloth and the fancy
    /// weaves.
    pub loom: bool,
    /// At a Spinning Wheel (tailoring plan PR 4): its own wheel spins a
    /// grade finer than a Spindle, and `WHEEL_SPEED` times as fast
    /// (`run_seconds`).
    pub wheel: bool,
}

/// Why a process can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessRefused {
    NoSteps,
    NoInput,
    /// The piece at this place isn't fibre, thread or cloth.
    NotStock(usize),
    /// The pieces aren't all alike (a loom's thread may differ in colour).
    Mixed,
    /// This step can't take what reaches it (thread to the Cards, plied
    /// thread spun again, a second Vat, ...).
    CantTake(Tool),
    /// Cutting out and sewing need a design.
    NeedsDesign(Tool),
    /// Tow combed.
    Combing,
    /// The Vat isn't heated.
    NoHeat,
    /// The Vat needs dye or water, not both; or a bottle that isn't dye.
    Bath,
    TooLittleDye,
    /// Water on what neither fulls nor felts (or cloth already fulled).
    NotFulling,
    /// A weave this thread can't take.
    Weave,
    /// Velvet, brocade and damask need a Loom bench.
    NeedsLoom,
    /// A pattern that needs two colours (tartan wool twill), or two colours
    /// with no pattern.
    Pattern,
    /// Lawn needs fine linen, plain; net plain.
    Cloth,
}

/// What a checked process gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Processed {
    /// The piece it makes, with its grams.
    pub form: StockForm,
    /// Tow combing left, with its grams.
    pub tow: Option<StockForm>,
    /// Dye used, in ml.
    pub dye_ml: u32,
    /// Dyed with an unfixed dye: a quality step poorer.
    pub unfixed: bool,
}

impl Process<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// Checks it for a crafter with `skills`, giving what it makes.
    pub fn check(&self, skills: &Skills) -> Result<Processed, ProcessRefused> {
        if self.steps.is_empty() {
            return Err(ProcessRefused::NoSteps);
        }
        let start = super::process_steps::merged(self)?;
        super::process_steps::run(self, start, skills)
    }
}
