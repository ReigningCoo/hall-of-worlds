//! A pottery order checked against what is carried and where (glass and
//! pottery plan PR 4): both sides use it, the server before each run and
//! when it lands. Carried tools come from the Potter's Wheel faced before
//! carried ones, else a town's (every tool at Common); the wheel only at a
//! Potter's Wheel, the kiln's firing only at a Kiln, lit (a town's always
//! is). The rules themselves are `Forming::check`, `Firing::check`,
//! `plan_forming`, `plan_firing`, `clay_use` and `fire_use`.

use super::{
    CLAY_VESSELS, ClayUse, FireRefused, Firing, FormRefused, Forming, GlazeUse, PotJob, PotStep,
    PotteryOrder, Tool, clay_use, fire_seconds, fire_use, form_seconds, plan_firing, plan_forming,
    ticks,
};
use crate::craft::{Draft, Planned, roll_id};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::skill::Skills;
use crate::vessel::any_vessel;

/// Where a potter is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Potshop<'a> {
    /// The tools of the Potter's Wheel faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// At a Potter's Wheel: the one faced, or a town's by its Potter.
    pub wheel: bool,
    /// At a Kiln: the one faced, or a town's.
    pub kiln: bool,
    /// Whether the Kiln is lit (a town's always is).
    pub lit: bool,
    /// In a town with a Potter (`crafting_bench::town_potters_wheel`).
    pub town: bool,
}

/// The best quality among `items` serving as `tool`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, tool: Tool) -> Option<Quality> {
    (items.filter(|item| tool.item() == Some(item.kind)))
        .filter_map(Item::tool_quality)
        .max()
}

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PotOrderRefused {
    /// A step's tool is nowhere to hand.
    NoTool(Tool),
    /// Something named isn't carried, or is named twice, or too little Sand
    /// or Grog is carried.
    NotCarried,
    Form(FormRefused),
    Fire(FireRefused),
}

/// A forming's or firing's parts, owning what `Forming` and `Firing` borrow.
#[derive(Clone, Debug)]
pub struct PotParts {
    pub draft: Draft,
    /// What it is rolled from (`craft::roll_id`): the same item weighed here,
    /// shown on the panel and made.
    pub rolls: Id,
    pub steps: Vec<PotStep>,
    /// The clay, or the Greenware fired.
    pub piece: Item,
    /// Sand and Grog for a forming.
    pub sand: u32,
    pub grog: u32,
    /// The glaze's and colourant's boxes for a firing.
    pub glaze: Option<Item>,
    pub colourant: Option<Item>,
    pub wheel: bool,
    pub kiln: bool,
}

impl PotParts {
    /// Any vessel asked for: one of clay's own that this row can throw from
    /// the clay and temper there are.
    fn settle_vessel(&mut self) {
        let request = &self.draft.request;
        if self.draft.kind != ItemKind::Vessel || request.vessel.is_some() {
            return;
        }
        self.draft.request.vessel = any_vessel(&CLAY_VESSELS, self.rolls, |vessel| {
            let mut trial = self.clone();
            trial.draft.request.vessel = Some(vessel);
            trial.with_forming(|forming| {
                forming.check().is_ok() && clay_use(forming, self.rolls).is_ok()
            })
        });
    }

    /// The forming, for the rules.
    pub fn with_forming<R>(&self, f: impl FnOnce(&Forming) -> R) -> R {
        f(&Forming {
            draft: &self.draft,
            steps: &self.steps,
            clay: &self.piece,
            sand: self.sand,
            grog: self.grog,
            wheel: self.wheel,
        })
    }

    /// The firing, for the rules.
    pub fn with_firing<R>(&self, f: impl FnOnce(&Firing) -> R) -> R {
        f(&Firing {
            draft: &self.draft,
            steps: &self.steps,
            greenware: &self.piece,
            glaze: self.glaze.as_ref(),
            colourant: self.colourant.as_ref(),
            kiln: self.kiln,
        })
    }

    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }
}

/// One run of an order checked.
#[derive(Clone, Debug)]
pub enum PotChecked {
    Form {
        parts: PotParts,
        /// What it takes.
        used: ClayUse,
        planned: Planned,
    },
    Fire {
        parts: PotParts,
        used: GlazeUse,
        planned: Planned,
    },
}

impl PotChecked {
    /// Its parts.
    pub fn parts(&self) -> &PotParts {
        match self {
            Self::Form { parts, .. } | Self::Fire { parts, .. } => parts,
        }
    }

    /// Its plan.
    pub fn planned(&self) -> &Planned {
        match self {
            Self::Form { planned, .. } | Self::Fire { planned, .. } => planned,
        }
    }

    /// How long one run takes, in action ticks.
    pub fn ticks(&self, skills: &Skills) -> u64 {
        let tools = self.parts().tools();
        ticks(match self {
            Self::Form { .. } => form_seconds(&tools, skills),
            Self::Fire { .. } => fire_seconds(&tools, skills),
        })
    }
}

impl Inventory {
    /// The step `tool` makes here: the wheel at a Potter's Wheel, the kiln's
    /// firing at a Kiln; a carried tool the bench's best, else the best
    /// carried, else a town's at Common; `None` if it is nowhere to hand.
    pub fn pot_tool(&self, tool: Tool, shop: &Potshop) -> Option<PotStep> {
        let step = |quality| PotStep { tool, quality };
        match tool {
            Tool::Wheel => return shop.wheel.then(|| step(None)),
            Tool::Kiln => return shop.kiln.then(|| step(None)),
            _ => {}
        }
        if let Some(quality) = shop.bench.and_then(|tools| best(tools.iter(), tool)) {
            return Some(step(Some(quality)));
        }
        let carried = self.stacks_where(|top| tool.item() == Some(top.kind));
        if let Some(quality) = best(carried.map(|(stack, _)| stack.top()), tool) {
            return Some(step(Some(quality)));
        }
        shop.town.then(|| step(Some(Quality::Common)))
    }

    /// The carried piece `id`, cloned.
    fn pot_piece_named(&self, id: Option<Id>) -> Result<Option<Item>, PotOrderRefused> {
        id.map(|id| self.carried_piece(id).cloned())
            .map(|piece| piece.ok_or(PotOrderRefused::NotCarried))
            .transpose()
    }

    /// Checks one run of `order` at `shop` for a potter with `skills`.
    pub fn check_pottery(
        &self,
        order: &PotteryOrder,
        shop: &Potshop,
        skills: &Skills,
    ) -> Result<PotChecked, PotOrderRefused> {
        let named = order.job.named();
        if !crate::craft::order_fits(order.steps.len(), named.len())
            || crate::craft::named_twice(&named)
        {
            return Err(PotOrderRefused::NotCarried);
        }
        let steps = (order.steps.iter())
            .map(|&tool| {
                self.pot_tool(tool, shop)
                    .ok_or(PotOrderRefused::NoTool(tool))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let missing = || PotOrderRefused::NotCarried;
        let (piece, sand, grog, glaze, colourant) = match order.job {
            PotJob::Form { clay, sand, grog } => {
                // No more than there is: `clay_use` says whether it is enough.
                let to_hand = |kind, asked: u32| match self.count_of(kind) {
                    0 if asked > 0 => Err(missing()),
                    carried => Ok(asked.min(carried)),
                };
                let sand = to_hand(ItemKind::Sand, sand)?;
                (clay, sand, to_hand(ItemKind::Grog, grog)?, None, None)
            }
            PotJob::Fire {
                greenware,
                glaze,
                colourant,
            } => (greenware, 0, 0, glaze, colourant),
        };
        let piece = self.pot_piece_named(Some(piece))?.ok_or_else(missing)?;
        let mut parts = PotParts {
            draft: order.draft,
            rolls: roll_id([&piece]),
            steps,
            piece,
            sand,
            grog,
            glaze: self.pot_piece_named(glaze)?,
            colourant: self.pot_piece_named(colourant)?,
            wheel: shop.wheel,
            kiln: shop.kiln && shop.lit,
        };
        match order.job {
            PotJob::Form { .. } => {
                parts.settle_vessel();
                let (used, planned) = parts
                    .with_forming(|forming| {
                        forming.check()?;
                        let used = clay_use(forming, parts.rolls)?;
                        Ok((used, plan_forming(forming, skills)))
                    })
                    .map_err(PotOrderRefused::Form)?;
                Ok(PotChecked::Form {
                    parts,
                    used,
                    planned,
                })
            }
            PotJob::Fire { .. } => {
                // Fired as it was thrown; `Firing::check` refuses another.
                let shape = parts.piece.work().and_then(|work| work.pot);
                let fired = shape.and_then(|shape| shape.fired_as(&parts.draft));
                parts.draft = fired.unwrap_or(parts.draft);
                let (used, planned) = parts
                    .with_firing(|firing| {
                        firing.check()?;
                        Ok((fire_use(firing)?, plan_firing(firing, skills)))
                    })
                    .map_err(PotOrderRefused::Fire)?;
                Ok(PotChecked::Fire {
                    parts,
                    used,
                    planned,
                })
            }
        }
    }
}
