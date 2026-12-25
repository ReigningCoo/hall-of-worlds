//! Working a whole process out, the same way on both sides: its chance, and
//! each output's ingredients, history, balance and least quality.

use super::grid::{Input, flow};
use super::size::{MOST_PORTIONS, joined};
use super::strain::{drain, lose_whey};
use super::{
    CookingSkills, Diet, Dish, Dishes, Heat, History, Ingredients, Portion, Process, Refused,
    Shape, Tool, balance, chance, classify, ingredient_quality, least_quality,
};
use crate::food::Rest;
use crate::item::Quality;

/// What one output (a step nothing takes on from) holds and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// The step it comes out of.
    pub step: usize,
    /// What is left in it of everything that went in, sources' included, but
    /// drained water and whey (`strain`), alike ones joined (`size::joined`),
    /// at most `MOST_PORTIONS`.
    pub portions: Vec<Portion>,
    /// Its steps (this session's and its sources') and the sub-skills at
    /// them, for an intermediate to carry on.
    pub history: History,
    /// What it is called and served as (`classify`).
    pub dish: Dish,
    pub diet: Diet,
    /// Wanting what its dish wants (`Dish::wants`).
    pub balance: i32,
    /// Its least quality, before the server's luck.
    pub quality: Quality,
    /// The millilitres of water still in it (drained unless its last step
    /// kept it): moromi from miso (`food::Rest::of`).
    pub water: u32,
}

/// A process worked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// In hundredths of a percent, by this session's steps alone.
    pub chance: u32,
    /// By the column, then the row, of the step each comes out of.
    pub outputs: Vec<Output>,
    /// Each step's tool, in the order given: the sub-skills practised.
    pub practised: Vec<Tool>,
    pub heat: Heat,
}

/// Works `process` out, or says why it can't be made.
pub fn plan(
    process: &Process,
    ingredients: &Ingredients,
    dishes: &Dishes,
    skills: CookingSkills,
) -> Result<Planned, Refused> {
    let flow = flow(process)?;
    if !process.fits() {
        return Err(Refused::TooMuch);
    }
    let known = |portions: &[Portion]| {
        portions.iter().all(|portion| match portion {
            Portion::Food { source, key, .. } => ingredients.get(*source, key).is_some(),
            Portion::Water { .. } => true,
        })
    };
    for (row, source) in process.sources.iter().enumerate() {
        if source.as_ref().is_some_and(|s| !known(&s.portions)) {
            return Err(Refused::UnknownInSource { row: row as u8 });
        }
    }
    for (i, step) in process.steps.iter().enumerate() {
        if !known(&step.portions) {
            return Err(Refused::UnknownIngredient { step: i });
        }
        if step.tool.needs_heat() && process.heat == Heat::Cold {
            return Err(Refused::NoHeat { step: i });
        }
        if step.tool.needs_liquid() && !has_liquid(process, &flow.inputs, i) {
            return Err(Refused::NoLiquid { step: i });
        }
    }
    let halves: u32 = process.steps.iter().map(|step| step.halves()).sum();
    let chance = chance(skills.cooking_percent(), halves);
    let outputs = (flow.ends.iter())
        .map(|&step| {
            // Each step goes on to one other at most, so each is gathered once.
            let held = gather(process, &flow.inputs, (skills, ingredients), step);
            let (history, water) = (held.history, held.water);
            let portions = joined(held.all);
            let shape = Shape::of(&history, &portions, water, ingredients);
            let dish = classify(&portions, &shape, ingredients, dishes);
            let balance = balance(&portions, ingredients, &dish.wants(dishes));
            let quality = least_quality(
                ingredient_quality(&portions),
                balance,
                &history,
                chance,
                process.heat,
            );
            let mut output = Output {
                step,
                diet: Diet::of(&portions, ingredients),
                portions: joined(held.left),
                history,
                dish,
                balance,
                quality,
                water,
            };
            // Stock is what was drained, not what was left in the Sieve.
            if held.drained > 0 && Rest::of(&output, ingredients) == Some(Rest::Stock) {
                let ml = held.drained;
                output.portions.push(Portion::Water { ml });
                output.portions = joined(output.portions);
            }
            output
        })
        .collect::<Vec<Output>>();
    let foodless = |out: &&Output| {
        let mut portions = out.portions.iter();
        portions.all(|portion| matches!(portion, Portion::Water { .. }))
    };
    if let Some(out) = outputs.iter().find(foodless) {
        return Err(Refused::OnlyWater { step: out.step });
    }
    if outputs.iter().any(|out| out.portions.len() > MOST_PORTIONS) {
        return Err(Refused::TooMuch);
    }
    Ok(Planned {
        chance,
        outputs,
        practised: process.steps.iter().map(|step| step.tool).collect(),
        heat: process.heat,
    })
}

/// Whether any water or milk goes into step `i`, put in there or before.
fn has_liquid(process: &Process, inputs: &[Vec<Input>], i: usize) -> bool {
    let any = |portions: &[Portion]| portions.iter().any(Portion::is_liquid);
    any(&process.steps[i].portions)
        || inputs[i].iter().any(|&input| match input {
            Input::Step(j) => has_liquid(process, inputs, j),
            Input::Source(row) => (process.sources.get(usize::from(row)))
                .and_then(Option::as_ref)
                .is_some_and(|source| any(&source.portions)),
        })
}

/// What a step holds, and what was done to it.
#[derive(Default)]
struct Gathered {
    /// Everything that went into it (its own portions after what it takes),
    /// for naming and judging it.
    all: Vec<Portion>,
    /// What is left of that: drained water and whey gone (`strain`).
    left: Vec<Portion>,
    /// Its steps and every one before it, with this cook's sub-skills, and its
    /// sources' histories.
    history: History,
    /// The millilitres of water still in it: water taken on to anything but a
    /// Cauldron is drained.
    water: u32,
    /// The millilitres its last step drained: a stock's.
    drained: u32,
}

impl Gathered {
    /// Takes on what a step before it, or a source, holds. A Sieve takes the
    /// whey of milk that hasn't been through one.
    fn take(&mut self, before: Gathered, tool: Tool) {
        let Gathered {
            all,
            mut left,
            history,
            water,
            ..
        } = before;
        if tool == Tool::Sieve && !history.tools.contains(&Tool::Sieve) {
            lose_whey(&mut left);
        }
        self.all.extend(all);
        self.left.extend(left);
        self.history.merge(&history);
        self.water += water;
    }
}

/// What step `i` holds, from every step and source before it.
fn gather(
    process: &Process,
    inputs: &[Vec<Input>],
    (skills, ingredients): (CookingSkills, &Ingredients),
    i: usize,
) -> Gathered {
    let step = &process.steps[i];
    let mut held = Gathered::default();
    for &input in &inputs[i] {
        match input {
            Input::Step(j) => {
                let before = gather(process, inputs, (skills, ingredients), j);
                held.take(before, step.tool);
            }
            Input::Source(row) => {
                if let Some(Some(carried)) = process.sources.get(usize::from(row)) {
                    let before = Gathered {
                        all: carried.portions.clone(),
                        left: carried.portions.clone(),
                        history: carried.history.clone(),
                        water: water_in(&carried.portions),
                        drained: 0,
                    };
                    held.take(before, step.tool);
                }
            }
        }
    }
    if step.tool != Tool::Cauldron {
        held.water = 0;
        held.drained = drain(&mut held.left, ingredients);
    }
    let mut own = step.portions.clone();
    if step.tool == Tool::Sieve {
        lose_whey(&mut own);
    }
    held.left.extend(own);
    held.all.extend(step.portions.iter().cloned());
    held.water += water_in(&step.portions);
    held.history.halves += step.halves();
    held.history.tools.push(step.tool);
    (held.history).add_root(step.tool, skills.sub_root(step.tool));
    held
}

/// The millilitres of water in these portions.
fn water_in(portions: &[Portion]) -> u32 {
    (portions.iter())
        .map(|portion| match portion {
            Portion::Water { ml } => *ml,
            Portion::Food { .. } => 0,
        })
        .sum()
}
