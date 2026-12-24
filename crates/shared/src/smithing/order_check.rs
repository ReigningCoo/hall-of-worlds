//! A smithing order checked against what is carried and where (smithing
//! plan PR 3): both sides use it, the server before each run and when it
//! lands. Each step's tools found (`smithy.rs`), hot steps' hammer and
//! tongs, then the work's own rules (`order_make.rs`, `order_ingots.rs`):
//! what it takes, its plan (chance, quality) and its seconds.

use super::{
    AlloyRefused, Blank, HiltRefused, HiltTaken, SmithRefused, SmithStep, SmithWork, SmithingOrder,
    Smithy, Step,
};
use crate::craft::{Draft, MaterialUse, Planned, Quench};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::material::Material;
use crate::skill::Skills;

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderRefused {
    /// A step's tools are nowhere to hand.
    NoTool(Step),
    /// A hot step without a smith's hammer carried.
    NoHammer,
    /// A hot step without tongs carried.
    NoTongs,
    /// Something named isn't carried, or is named twice.
    NotCarried,
    /// The bottle named for the quench holds no quench liquid.
    QuenchLiquid,
    /// The ingot is too small for the draft.
    TooLittle,
    /// A key without a carried key to copy, or a key to copy for anything
    /// else.
    KeyToCopy,
    /// The metals don't alloy.
    Alloy(AlloyRefused),
    /// What is given for a handle can't be fitted (PR 7).
    Hilt(HiltRefused),
    /// The smithing rules refuse it.
    Smith(SmithRefused),
}

impl From<HiltRefused> for OrderRefused {
    fn from(why: HiltRefused) -> Self {
        Self::Hilt(why)
    }
}

impl From<SmithRefused> for OrderRefused {
    fn from(why: SmithRefused) -> Self {
        Self::Smith(why)
    }
}

/// What one run works on, as carried now.
#[derive(Clone, Debug)]
pub enum SmithInputs {
    /// An ingot shaped into `draft`'s blank.
    Shape {
        ingot: Item,
        draft: Draft,
        blank: Blank,
        metal: Material,
        /// What the blank is weighed and later finished by
        /// (`craft::roll_id`), and what it takes from the ingot.
        rolls: Id,
        used: MaterialUse,
    },
    /// A blank finished into `draft`'s item, with the quench liquid and its
    /// bottle.
    Finish {
        piece: Item,
        draft: Draft,
        quench: Option<(Quench, Id)>,
        /// The lock a key is filed to (the copied key's).
        lock: Option<Id>,
        /// The handle fitted, and the stacks it takes from.
        hilt: HiltTaken,
    },
    /// Two ingots welded and folded.
    Weld { a: Item, b: Item, folds: u8 },
    /// Metals melted together into `metal`: the kindling stack and the
    /// pieces it gives steel.
    Alloy {
        a: Item,
        b: Option<Item>,
        kindling: Option<(Id, u32)>,
        metal: Material,
    },
}

/// One run checked.
#[derive(Clone, Debug)]
pub struct SmithChecked {
    pub steps: Vec<SmithStep>,
    pub inputs: SmithInputs,
    /// The chance, history and least quality before the server's rolls.
    pub planned: Planned,
    /// How long the run takes.
    pub seconds: u32,
    /// The product sub-skill its draft is checked against, if any.
    pub product: Option<&'static str>,
}

impl SmithChecked {
    /// The run's length in action ticks.
    pub fn ticks(&self) -> u64 {
        u64::from(self.seconds.max(1)) * ACTION_TICKS_PER_SECOND as u64
    }

    /// The sub-skills a run practises: every step's general ones, and the
    /// product one when a draft is made.
    pub fn practised(&self) -> Vec<&'static str> {
        let general = self.steps.iter().flat_map(|worked| worked.step.skills());
        general.copied().chain(self.product).collect()
    }
}

impl Inventory {
    /// Checks one run of `order` at `smithy` for a smith with `skills`.
    pub fn check_smithing(
        &self,
        order: &SmithingOrder,
        smithy: &Smithy,
        skills: &Skills,
    ) -> Result<SmithChecked, OrderRefused> {
        if order.steps.is_empty() {
            return Err(SmithRefused::NoSteps.into());
        }
        // What it names is a fixed few, whatever the work.
        if !crate::craft::order_fits(order.steps.len(), 0) {
            return Err(OrderRefused::NotCarried);
        }
        let mut steps = Vec::new();
        for &step in &order.steps {
            let worked = self
                .smith_step(step, smithy)
                .ok_or(OrderRefused::NoTool(step))?;
            steps.push(worked);
        }
        if order.steps.iter().any(|step| step.is_hot()) {
            if !self.has_smiths_hammer() {
                return Err(OrderRefused::NoHammer);
            }
            if !self.has_tongs() {
                return Err(OrderRefused::NoTongs);
            }
        }
        match &order.work {
            SmithWork::Shape { ingot, draft } => {
                self.check_shape(steps, *ingot, draft, smithy, skills)
            }
            SmithWork::Finish {
                piece,
                draft,
                quench,
                copy,
                hilt,
            } => {
                let named = (*piece, *quench, *copy, *hilt);
                self.check_finish(steps, named, draft, smithy, skills)
            }
            SmithWork::Weld { a, b, folds } => {
                self.check_welding(steps, (*a, *b), *folds, smithy, skills)
            }
            SmithWork::Alloy { a, b, kindling } => {
                self.check_alloying(steps, (*a, *b), *kindling, smithy, skills)
            }
        }
    }

    /// A carried item the order names, as carried now.
    pub(super) fn smith_piece(&self, id: Id) -> Result<&Item, OrderRefused> {
        self.carried_piece(id).ok_or(OrderRefused::NotCarried)
    }
}
