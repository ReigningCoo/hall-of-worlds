//! A formula (crafting panels plan PR 6, the Codex): a process written down
//! by kinds rather than by carried stacks, so it can be kept in the recipe
//! book (`recipe::Own::Alchemy`) and made again from whatever matching
//! stacks are carried. Herbs and fungi by key, liquids, solids, and a
//! stored source's or a Filter's Powder as they were (any of their form
//! matches them). Checked by the same rules as an order (`plan`) on stand-ins
//! (herbs at Common), so any process the rules accept may be written.

use serde::{Deserialize, Serialize};

use super::{
    AlchemyOrder, AlchemySkills, Apparatus, OrderStep, Planned, Process, Refused, Solid, Solvent,
    Step, Stored, plan,
};
use crate::brewing::{GroundHerb, Ingredient, ingredient_of};
use crate::fungus::Fungi;
use crate::herb::Herbs;
use crate::id::Id;
use crate::item::{Inventory, Quality};
use crate::potion::{Contents, Liquid};

/// The most steps a formula may have.
pub const MOST_FORMULA_STEPS: usize = 16;
/// The most herbs a Mortar takes (more kinds than Alchemy allows still go
/// in, halving the chance for each).
pub const MOST_HERBS: usize = 8;

/// A herb, or a fungus used like one, by its table and key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HerbKey {
    pub ingredient: Ingredient,
    pub key: String,
}

/// One step of a formula: an apparatus and what goes into it, by kind (as
/// `OrderStep`, a liquid listed twice used twice).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FormulaStep {
    Mortar {
        herbs: Vec<HerbKey>,
        solvent: Option<Liquid>,
    },
    Retort {
        liquids: Vec<Liquid>,
        solid: Option<Solid>,
    },
    Alembic {
        alcohol: Option<Liquid>,
    },
    /// Was `Crucible` (smithing plan PR 1 renamed it), so that name loads.
    #[serde(alias = "Crucible")]
    Cupel,
    /// The Powder's doses as written (any Powder makes it).
    Filter {
        powder: Option<Contents>,
    },
    Pelican,
}

impl FormulaStep {
    /// The apparatus it uses.
    pub fn apparatus(&self) -> Apparatus {
        match self {
            Self::Mortar { .. } => Apparatus::Mortar,
            Self::Retort { .. } => Apparatus::Retort,
            Self::Alembic { .. } => Apparatus::Alembic,
            Self::Cupel => Apparatus::Cupel,
            Self::Filter { .. } => Apparatus::Filter,
            Self::Pelican => Apparatus::Pelican,
        }
    }
}

/// A process by kinds: perhaps a stored source (as written; any carried one
/// of its form makes it), then the steps.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Formula {
    pub source: Option<Stored>,
    pub steps: Vec<FormulaStep>,
}

/// Why a formula can't be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormulaRefused {
    /// More than `MOST_FORMULA_STEPS` steps, or `MOST_HERBS` herbs a Mortar.
    TooBig,
    /// A herb or fungus no table has (or a fungus with no herb effects).
    UnknownHerb,
    /// A Mortar's solvent that is neither an oil nor pure alcohol.
    Solvent,
    /// The rules refused the process.
    Rules(Refused),
}

impl Formula {
    /// The formula an order is, by the kinds of the carried stacks it names;
    /// `None` if one isn't carried or isn't what its place takes.
    pub fn of_order(order: &AlchemyOrder, carried: &Inventory) -> Option<Formula> {
        let top = |id: &Id| carried.find(*id).map(|stack| stack.top());
        let liquid = |id: &Id| top(id)?.bottle()?.liquid.clone();
        // A place left empty, or the liquid in the stack put there.
        let some = |id: &Option<Id>| match id {
            Some(id) => liquid(id).map(Some),
            None => Some(None),
        };
        let source = match &order.source {
            Some(id) => {
                let (form, contents) = top(id)?.mixture()?;
                let contents = contents.clone();
                Some(Stored { form, contents })
            }
            None => None,
        };
        let mut steps = Vec::new();
        for step in &order.steps {
            steps.push(match step {
                OrderStep::Mortar { herbs, solvent } => FormulaStep::Mortar {
                    herbs: (herbs.iter())
                        .map(|id| {
                            let (ingredient, key) = ingredient_of(top(id)?)?;
                            Some(HerbKey { ingredient, key })
                        })
                        .collect::<Option<_>>()?,
                    solvent: some(solvent)?,
                },
                OrderStep::Retort { liquids, solid } => FormulaStep::Retort {
                    liquids: liquids.iter().map(liquid).collect::<Option<_>>()?,
                    solid: match solid {
                        Some(id) => Some(Solid::of_item(top(id)?)?),
                        None => None,
                    },
                },
                OrderStep::Alembic { alcohol } => FormulaStep::Alembic {
                    alcohol: some(alcohol)?,
                },
                OrderStep::Cupel => FormulaStep::Cupel,
                OrderStep::Filter { powder } => FormulaStep::Filter {
                    powder: match powder {
                        Some(id) => Some(top(id)?.powder()?.contents.clone()),
                        None => None,
                    },
                },
                OrderStep::Pelican => FormulaStep::Pelican,
            });
        }
        Some(Formula { source, steps })
    }

    /// The process it stands for, with every herb at Common, or why not.
    pub fn process<'a>(&'a self, herbs: &'a Herbs) -> Result<Process<'a>, FormulaRefused> {
        if self.steps.len() > MOST_FORMULA_STEPS {
            return Err(FormulaRefused::TooBig);
        }
        let mut steps = Vec::new();
        for step in &self.steps {
            steps.push(match step {
                FormulaStep::Mortar {
                    herbs: keys,
                    solvent,
                } => {
                    if keys.len() > MOST_HERBS {
                        return Err(FormulaRefused::TooBig);
                    }
                    let ground = (keys.iter())
                        .map(|key| ground(key, herbs).ok_or(FormulaRefused::UnknownHerb))
                        .collect::<Result<_, _>>()?;
                    let solvent = match solvent {
                        None => Solvent::Dry,
                        Some(Liquid::Oil(oil)) => Solvent::Oil(*oil),
                        Some(Liquid::Alcohol) => Solvent::Alcohol,
                        Some(_) => return Err(FormulaRefused::Solvent),
                    };
                    Step::Mortar {
                        herbs: ground,
                        solvent,
                    }
                }
                FormulaStep::Retort { liquids, solid } => Step::Retort {
                    liquids: liquids.clone(),
                    solid: *solid,
                },
                FormulaStep::Alembic { alcohol } => Step::Alembic {
                    fed: alcohol.clone(),
                },
                FormulaStep::Cupel => Step::Cupel,
                FormulaStep::Filter { powder } => Step::Filter {
                    powder: powder.clone(),
                },
                FormulaStep::Pelican => Step::Pelican,
            });
        }
        Ok(Process {
            source: self.source.clone(),
            steps,
            at_bench: false,
        })
    }

    /// What it makes by the rules (herbs at Common), or why it can't be
    /// written: the server writes any formula this accepts.
    pub fn check(&self, herbs: &Herbs, skills: AlchemySkills) -> Result<Planned, FormulaRefused> {
        plan(&self.process(herbs)?, skills).map_err(FormulaRefused::Rules)
    }
}

/// A herb (or fungus with herb effects) by key, at Common.
fn ground<'a>(key: &HerbKey, herbs: &'a Herbs) -> Option<GroundHerb<'a>> {
    match key.ingredient {
        Ingredient::Herb => Some(GroundHerb::herb(herbs.get(&key.key)?, Quality::Common)),
        Ingredient::Fungus => {
            let def = Fungi::built_in().get(&key.key)?;
            (!def.herb.is_empty()).then(|| GroundHerb::fungus(def))
        }
    }
}
