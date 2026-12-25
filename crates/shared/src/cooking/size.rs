//! How large a cooking process may be: what one step takes (the Cooking
//! panel's own limits), checked before anything of an order is looked up,
//! and what an output may hold in all, so an intermediate cooked again and
//! again never grows without end.

use super::{
    CookOrder, MOST_COLUMNS, MOST_ROWS, OrderInput, OrderRefused, Portion, Process, Recipe, Refused,
};

/// The most stacks of food one step takes.
pub const MOST_FOODS: usize = 6;
/// The most stacks of liquid one step takes, besides the water faced (once):
/// milk, honey and water, as rice pudding needs away from water.
pub const MOST_LIQUIDS: usize = 3;
/// The most millilitres of the water faced one step takes: well over what any
/// dish's recipe needs, and more than the panel's taps give.
pub const MOST_FACED_ML: u32 = 5_000;
/// The most different portions one output, or a source, may hold.
pub const MOST_PORTIONS: usize = 128;
/// The most steps, and the most intermediates, in an output's history.
pub const MOST_HISTORY: usize = 128;
/// The most one process may hold in all: a tonne.
pub const MOST_GRAMS: u64 = 1_000_000;

/// The most steps the grid has room for.
const MOST_STEPS: usize = MOST_ROWS as usize * MOST_COLUMNS as usize;
/// The most inputs a step of a loaded recipe may have: more than a step now
/// takes, for recipes written before there was a limit.
const MOST_WRITTEN_INPUTS: usize = 32;

/// Whether one step may take these inputs.
pub(super) fn inputs_fit(inputs: &[OrderInput]) -> bool {
    let (mut foods, mut liquids, mut faced) = (0, 0, 0);
    for input in inputs {
        match input {
            OrderInput::Food { .. } | OrderInput::Weighed { .. } => foods += 1,
            OrderInput::Liquid { .. } => liquids += 1,
            OrderInput::WaterFaced { .. } => faced += 1,
        }
    }
    foods <= MOST_FOODS && liquids <= MOST_LIQUIDS && faced <= 1
}

impl CookOrder {
    /// Whether it is small enough to look at, or why not.
    pub fn fits(&self) -> Result<(), OrderRefused> {
        if self.sources.len() > usize::from(MOST_ROWS) {
            return Err(OrderRefused::Rules(Refused::Rows));
        }
        let fits = self.steps.len() <= MOST_STEPS
            && self.steps.iter().all(|step| inputs_fit(&step.inputs));
        fits.then_some(())
            .ok_or(OrderRefused::Rules(Refused::TooMuch))
    }
}

impl Recipe {
    /// Whether a loaded recipe is no larger than one that could be written.
    pub fn fits(&self) -> bool {
        self.sources.len() <= usize::from(MOST_ROWS)
            && self.steps.len() <= MOST_STEPS
            && (self.steps.iter()).all(|step| step.inputs.len() <= MOST_WRITTEN_INPUTS)
    }
}

impl Process {
    /// Whether what it takes, its sources' past with it, is within the most.
    pub(super) fn fits(&self) -> bool {
        let sources = || self.sources.iter().flatten();
        let portions = (sources().map(|source| &source.portions))
            .chain(self.steps.iter().map(|step| &step.portions));
        let grams: u64 = portions.clone().flatten().map(grams).sum();
        let steps: usize = sources().map(|source| source.history.tools.len()).sum();
        let rests: usize = sources().map(|source| source.history.rests.len()).sum();
        portions.into_iter().all(|held| held.len() <= MOST_PORTIONS)
            && grams <= MOST_GRAMS
            && steps + self.steps.len() <= MOST_HISTORY
            && rests <= MOST_HISTORY
    }
}

/// What a portion weighs, water a gram a millilitre.
fn grams(portion: &Portion) -> u64 {
    u64::from(match portion {
        Portion::Food { grams, .. } => *grams,
        Portion::Water { ml } => *ml,
    })
}

/// `portions` with those alike (the same food at the same quality, or water)
/// added up into one, in the order first met.
pub(super) fn joined(portions: Vec<Portion>) -> Vec<Portion> {
    let mut out: Vec<Portion> = Vec::new();
    for portion in portions {
        let alike = out.iter_mut().find(|had| match (&**had, &portion) {
            (Portion::Water { .. }, Portion::Water { .. }) => true,
            (
                Portion::Food {
                    source: a,
                    key: b,
                    quality: c,
                    ..
                },
                Portion::Food {
                    source,
                    key,
                    quality,
                    ..
                },
            ) => (a, b, c) == (source, key, quality),
            _ => false,
        });
        match (alike, &portion) {
            (Some(Portion::Food { grams, .. }), Portion::Food { grams: more, .. }) => {
                *grams = grams.saturating_add(*more);
            }
            (Some(Portion::Water { ml }), Portion::Water { ml: more }) => {
                *ml = ml.saturating_add(*more);
            }
            _ => out.push(portion),
        }
    }
    out
}

#[cfg(test)]
mod tests;
