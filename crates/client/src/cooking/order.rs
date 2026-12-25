//! The process on the panel as an order for the server (`CookOrder`), what
//! one run makes by the server's own check (`Inventory::check_cooking`) at
//! the kitchen the player is at, and how many runs what is carried allows.

use shared::cooking::{
    Checked, CookOrder, CookingSkills, Dishes, Ingredients, MOST_REPEATS, OrderInput, OrderRefused,
    OrderStep,
};
use shared::food::Rest;
use shared::item::{Inventory, ItemKind};
use shared::pour::{BOTTLE_ML, Held};

use super::bench::{Bench, Kind, ROWS, Station};
use super::kitchen::KitchenNow;

impl Station {
    /// The step as asked for: its boxes sorted into foods, those weighed,
    /// then liquids.
    fn order_step(&self) -> OrderStep {
        let foods = (self.put(Kind::Food).into_iter())
            .map(|(stack, count)| OrderInput::Food { stack, count });
        let weighed = (self.put(Kind::Weighed).into_iter())
            .map(|(stack, grams)| OrderInput::Weighed { stack, grams });
        let liquids = (self.put(Kind::Liquid).into_iter())
            .map(|(stack, ml)| OrderInput::Liquid { stack, ml });
        let faced = (self.faced > 0).then_some(OrderInput::WaterFaced { ml: self.faced });
        OrderStep {
            tool: self.tool,
            column: self.column,
            row: self.row,
            height: self.height,
            inputs: foods.chain(weighed).chain(liquids).chain(faced).collect(),
        }
    }
}

impl Bench {
    /// The steps in the order they are run and shown filling: by column,
    /// then row.
    pub(super) fn in_order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.steps.len()).collect();
        order.sort_by_key(|&at| (self.steps[at].column, self.steps[at].row));
        order
    }

    /// The process as asked for, run `count` times, at `kitchen`.
    pub(super) fn order(&self, count: u32, kitchen: &KitchenNow) -> CookOrder {
        CookOrder {
            bench: kitchen.bench,
            rows: ROWS as u8,
            sources: self.sources.to_vec(),
            steps: (self.in_order().into_iter())
                .map(|at| self.steps[at].order_step())
                .collect(),
            culture: self.culture,
            count,
        }
    }

    /// What one run makes from what is carried at `kitchen`, or why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        kitchen: &KitchenNow,
        skills: CookingSkills,
    ) -> Result<Checked, OrderRefused> {
        let order = self.order(1, kitchen);
        let (ingredients, dishes) = (Ingredients::built_in(), Dishes::built_in());
        carried.check_cooking(&order, kitchen.kitchen(), ingredients, dishes, skills)
    }

    /// How many runs what is carried is enough for: each stack's count (or
    /// what a vessel or cask holds, or butchered pieces weigh) over what one run uses of it, at most
    /// `MOST_REPEATS`, at least 1. Sources in a hearth's storage allow one,
    /// and a culture one a run when what one run makes (`checked`) ferments.
    pub(super) fn most_runs(&self, carried: &Inventory, checked: Option<&Checked>) -> u32 {
        let runs = self.uses().into_iter().map(|(id, count, much)| {
            let Some(stack) = carried.find(id) else {
                return 1;
            };
            let top = stack.top();
            match Held::of(top) {
                Some(held) if much > 0 && top.kind != ItemKind::Bottle => held.ml / much,
                None if much > 0 => stack.total_weight() / much,
                _ => stack.count() / (count + much / BOTTLE_ML).max(1),
            }
        });
        let cultures = (self.culture)
            .filter(|_| checked.is_some_and(ferments))
            .map(|id| carried.find(id).map_or(1, |stack| stack.count()));
        runs.chain(cultures)
            .min()
            .unwrap_or(1)
            .clamp(1, MOST_REPEATS)
    }
}

/// Whether anything one run makes takes a culture in to ferment: only then
/// is one used.
fn ferments(checked: &Checked) -> bool {
    let ingredients = Ingredients::built_in();
    (checked.planned.outputs.iter())
        .filter_map(|output| Rest::of(output, ingredients))
        .any(|rest| rest.culture().is_some())
}
