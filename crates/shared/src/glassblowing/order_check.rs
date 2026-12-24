//! A glassblowing order checked against what is carried and where (glass
//! and pottery plan PR 4): both sides use it, the server before each run and
//! when it lands. Tools come from the Glass Furnace faced before carried
//! ones, else a town's (every tool at Common); the lehr only at a furnace.
//! Nothing is done unless the furnace is lit (a town's always is). The rules
//! themselves are `Melt::check`, `Blowing::check`, `plan_melt`,
//! `plan_blowing` and `glass_use`.

use super::{
    BlowRefused, Blowing, GLASS_VESSELS, GlassJob, GlassStep, GlassblowingOrder, Melt, MeltChecked,
    MeltRefused, Tool, blow_seconds, glass_use, melt_seconds, plan_blowing, plan_melt, ticks,
};
use crate::craft::{Draft, MaterialUse, Planned, roll_id};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::skill::Skills;
use crate::vessel::any_vessel;

/// Where a glassblower is working.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glassworks<'a> {
    /// The tools of the Glass Furnace faced, if at one.
    pub bench: Option<&'a [Item]>,
    /// In a town with a Glassworks: its virtual Glass Furnace
    /// (`crafting_bench::town_glass_furnace`), always lit.
    pub town: bool,
    /// Whether the Glass Furnace faced is lit.
    pub lit: bool,
}

impl Glassworks<'_> {
    /// Whether there is a lit furnace to work at.
    pub fn furnace(&self) -> bool {
        self.town || (self.bench.is_some() && self.lit)
    }
}

/// The best quality among `items` serving as `tool`.
fn best<'a>(items: impl Iterator<Item = &'a Item>, tool: Tool) -> Option<Quality> {
    (items.filter(|item| tool.item() == Some(item.kind)))
        .filter_map(Item::tool_quality)
        .max()
}

/// Why an order can't be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassOrderRefused {
    /// A step's tool (or the Glass Pot for a melt) is nowhere to hand.
    NoTool(Tool),
    /// Something named isn't carried, or is named twice, or too little Sand
    /// or Lime is carried.
    NotCarried,
    Melt(MeltRefused),
    Blow(BlowRefused),
}

/// A melt's parts, owning what `Melt` borrows.
#[derive(Clone, Debug)]
pub struct MeltParts {
    pub sand: u32,
    pub lime: u32,
    pub flux: Option<Item>,
    pub cullet: Vec<Item>,
    pub colourant: Option<Item>,
    pub furnace: bool,
    /// The Glass Pot's quality.
    pub pot: Quality,
}

impl MeltParts {
    /// The melt, for the rules.
    pub fn with_melt<R>(&self, f: impl FnOnce(&Melt) -> R) -> R {
        let cullet: Vec<&Item> = self.cullet.iter().collect();
        f(&Melt {
            sand: self.sand,
            flux: self.flux.as_ref(),
            lime: self.lime,
            cullet: &cullet,
            colourant: self.colourant.as_ref(),
            furnace: self.furnace,
        })
    }
}

/// A blowing's parts, owning what `Blowing` borrows.
#[derive(Clone, Debug)]
pub struct BlowParts {
    pub draft: Draft,
    /// What it is rolled from (`craft::roll_id`): the same item weighed here,
    /// shown on the panel and made.
    pub rolls: Id,
    pub steps: Vec<GlassStep>,
    pub glass: Item,
    pub mould: bool,
    pub furnace: bool,
}

impl BlowParts {
    /// Any vessel asked for: one of glass's own that this row can blow from
    /// the glass there is.
    fn settle_vessel(&mut self) {
        let request = &self.draft.request;
        if self.draft.kind != ItemKind::Vessel || request.vessel.is_some() {
            return;
        }
        self.draft.request.vessel = any_vessel(&GLASS_VESSELS, self.rolls, |vessel| {
            let mut trial = self.clone();
            trial.draft.request.vessel = Some(vessel);
            trial.with_blowing(|blowing| {
                blowing.check().is_ok() && glass_use(blowing, self.rolls).is_ok()
            })
        });
    }

    /// The blowing, for the rules.
    pub fn with_blowing<R>(&self, f: impl FnOnce(&Blowing) -> R) -> R {
        f(&Blowing {
            draft: &self.draft,
            steps: &self.steps,
            glass: &self.glass,
            mould: self.mould,
            furnace: self.furnace,
        })
    }

    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }
}

/// One run of an order checked.
#[derive(Clone, Debug)]
pub enum GlassChecked {
    Melt {
        /// Boxed, as a blowing's: both hold whole items.
        parts: Box<MeltParts>,
        checked: MeltChecked,
        planned: Planned,
    },
    Blow {
        parts: Box<BlowParts>,
        /// What it takes.
        used: MaterialUse,
        planned: Planned,
    },
}

impl GlassChecked {
    /// Its plan.
    pub fn planned(&self) -> &Planned {
        match self {
            Self::Melt { planned, .. } | Self::Blow { planned, .. } => planned,
        }
    }

    /// The tools whose sub-skills it practises.
    pub fn tools(&self) -> Vec<Tool> {
        match self {
            Self::Melt { .. } => vec![Tool::GlassPot],
            Self::Blow { parts, .. } => parts.tools(),
        }
    }

    /// How long one run takes, in action ticks.
    pub fn ticks(&self, skills: &Skills) -> u64 {
        ticks(match self {
            Self::Melt { checked, .. } => melt_seconds(checked.grams, skills),
            Self::Blow { parts, .. } => blow_seconds(&parts.tools(), skills),
        })
    }
}

impl Inventory {
    /// The step `tool` makes here: the furnace's best, else the best carried,
    /// else a town's at Common; the lehr at a furnace; `None` if it is
    /// nowhere to hand.
    pub fn glass_tool(&self, tool: Tool, works: &Glassworks) -> Option<GlassStep> {
        let step = |quality| GlassStep { tool, quality };
        if tool == Tool::Lehr {
            return (works.bench.is_some() || works.town).then(|| step(None));
        }
        if let Some(quality) = works.bench.and_then(|tools| best(tools.iter(), tool)) {
            return Some(step(Some(quality)));
        }
        let carried = self.stacks_where(|top| tool.item() == Some(top.kind));
        if let Some(quality) = best(carried.map(|(stack, _)| stack.top()), tool) {
            return Some(step(Some(quality)));
        }
        works.town.then(|| step(Some(Quality::Common)))
    }

    /// The carried piece `id`, cloned.
    fn glass_piece_named(&self, id: Id) -> Result<Item, GlassOrderRefused> {
        (self.carried_piece(id).cloned()).ok_or(GlassOrderRefused::NotCarried)
    }

    /// Checks one run of `order` at `works` for a glassblower with `skills`.
    pub fn check_glassblowing(
        &self,
        order: &GlassblowingOrder,
        works: &Glassworks,
        skills: &Skills,
    ) -> Result<GlassChecked, GlassOrderRefused> {
        let named = order.job.named();
        let steps = match &order.job {
            GlassJob::Melt { .. } => 0,
            GlassJob::Blow { steps, .. } => steps.len(),
        };
        if !crate::craft::order_fits(steps, named.len()) || crate::craft::named_twice(&named) {
            return Err(GlassOrderRefused::NotCarried);
        }
        match &order.job {
            GlassJob::Melt {
                sand,
                lime,
                flux,
                cullet,
                colourant,
            } => {
                if self.count_of(ItemKind::Sand) < *sand || self.count_of(ItemKind::Lime) < *lime {
                    return Err(GlassOrderRefused::NotCarried);
                }
                let pot = self.glass_tool(Tool::GlassPot, works);
                let pot = pot.ok_or(GlassOrderRefused::NoTool(Tool::GlassPot))?;
                let piece = |id: &Option<Id>| id.map(|id| self.glass_piece_named(id)).transpose();
                let parts = MeltParts {
                    sand: *sand,
                    lime: *lime,
                    flux: piece(flux)?,
                    cullet: (cullet.iter())
                        .map(|&id| self.glass_piece_named(id))
                        .collect::<Result<_, _>>()?,
                    colourant: piece(colourant)?,
                    furnace: works.furnace(),
                    pot: pot.quality.unwrap_or(Quality::Common),
                };
                let (checked, planned) = parts.with_melt(|melt| {
                    let checked = melt.check().map_err(GlassOrderRefused::Melt)?;
                    Ok((checked, plan_melt(melt, &checked, Some(parts.pot), skills)))
                })?;
                Ok(GlassChecked::Melt {
                    parts: Box::new(parts),
                    checked,
                    planned,
                })
            }
            GlassJob::Blow {
                draft,
                steps,
                glass,
                mould,
            } => {
                let steps = (steps.iter())
                    .map(|&tool| {
                        self.glass_tool(tool, works)
                            .ok_or(GlassOrderRefused::NoTool(tool))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let glass = self.glass_piece_named(*glass)?;
                let mut parts = BlowParts {
                    draft: *draft,
                    rolls: roll_id([&glass]),
                    steps,
                    glass,
                    mould: *mould,
                    furnace: works.furnace(),
                };
                parts.settle_vessel();
                let (used, planned) = parts
                    .with_blowing(|blowing| {
                        blowing.check()?;
                        let used = glass_use(blowing, parts.rolls)?;
                        Ok((used, plan_blowing(blowing, skills)))
                    })
                    .map_err(GlassOrderRefused::Blow)?;
                Ok(GlassChecked::Blow {
                    parts: Box::new(parts),
                    used,
                    planned,
                })
            }
        }
    }
}
