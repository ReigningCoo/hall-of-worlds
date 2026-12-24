//! How large a process may be, asked for (`AlchemyOrder`) or written down
//! (`Formula`): its steps, a Mortar's herbs and a Retort's liquids, checked
//! before anything is looked up; and that a formula's drinks are ones that
//! can be made, as it carries them whole.

use super::{
    AlchemyOrder, Formula, FormulaRefused, FormulaStep, MOST_FORMULA_STEPS, MOST_HERBS, OrderStep,
    RETORT_UNITS, Refused,
};
use crate::potion::{Liquid, PURE_STRENGTH};

impl AlchemyOrder {
    /// Whether it is small enough to look at, or what is too much.
    pub fn fits(&self) -> Result<(), Refused> {
        let sizes = self.steps.iter().map(|step| match step {
            OrderStep::Mortar { herbs, .. } => (herbs.len(), 0),
            OrderStep::Retort { liquids, .. } => (0, liquids.len()),
            _ => (0, 0),
        });
        fits(self.steps.len(), sizes)
    }
}

impl Formula {
    /// Whether it is small enough, and its drinks can be made.
    pub fn fits(&self) -> Result<(), FormulaRefused> {
        let sizes = self.steps.iter().map(|step| match step {
            FormulaStep::Mortar { herbs, .. } => (herbs.len(), 0),
            FormulaStep::Retort { liquids, .. } => (0, liquids.len()),
            _ => (0, 0),
        });
        fits(self.steps.len(), sizes).map_err(|why| match why {
            Refused::TooBig => FormulaRefused::TooBig,
            why => FormulaRefused::Rules(why),
        })?;
        let known = self.steps.iter().all(|step| match step {
            FormulaStep::Mortar { solvent, .. } => solvent.iter().all(can_be_made),
            FormulaStep::Retort { liquids, .. } => liquids.iter().all(can_be_made),
            FormulaStep::Alembic { alcohol } => alcohol.iter().all(can_be_made),
            FormulaStep::Cupel | FormulaStep::Filter { .. } | FormulaStep::Pelican => true,
        });
        known.then_some(()).ok_or(FormulaRefused::Drink)
    }
}

/// `sizes`: each step's herbs and liquids.
fn fits(steps: usize, mut sizes: impl Iterator<Item = (usize, usize)>) -> Result<(), Refused> {
    if steps > MOST_FORMULA_STEPS {
        return Err(Refused::TooBig);
    }
    sizes.try_for_each(|(herbs, liquids)| match (herbs, liquids) {
        (herbs, _) if herbs > MOST_HERBS => Err(Refused::TooBig),
        (_, liquids) if liquids > RETORT_UNITS => Err(Refused::TooMuchLiquid),
        _ => Ok(()),
    })
}

/// Whether a drink is one that can be made: from a known fruit or grain, no
/// stronger than pure alcohol, no more vinegar than all of it. Any other
/// liquid is the rules' to refuse.
fn can_be_made(liquid: &Liquid) -> bool {
    match liquid {
        Liquid::Drink(drink) => {
            drink.base.is_known() && drink.strength <= PURE_STRENGTH && drink.vinegar <= 1000
        }
        Liquid::Vinegar(base) => base.is_known(),
        _ => true,
    }
}

#[cfg(test)]
mod tests;
