//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_tailoring`) where the player
//! is working, and how many runs what is carried allows. With no design
//! the row is a process of the fibre, thread or cloth in its boxes; with a
//! design from the Designs tab it makes it from the cloth and thread. Dye
//! goes by stacks: as many bottles as the bath needs, from the first
//! stacks first (every bottle named is emptied).

use shared::id::Id;
use shared::item::Inventory;
use shared::skill::Skills;
use shared::tailoring::{BOTTLE_ML, TailorChecked, TailorJob, TailorRefused, TailoringOrder};

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use super::limits::to_hand;

/// The most runs one Start asks for.
pub(super) const MOST_RUNS: u32 = 99;

/// Why the row can't be run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unready {
    /// No steps.
    NoSteps,
    /// Nothing in the boxes to work, with no design.
    NoInput,
    /// The rules refuse it.
    Refused(TailorRefused),
}

/// The Dye stacks on the row with every bottle in each.
fn every_bottle(bench: &Bench, carried: &Inventory) -> Vec<(Id, u32)> {
    (bench.all(&[Kind::Dye]).into_iter())
        .filter_map(|id| Some((id, to_hand(carried, id)?.count())))
        .collect()
}

/// Only as many bottles as `ml` of dye needs, from the first stacks first.
pub(super) fn bottles_for(dyes: &[(Id, u32)], ml: u32) -> Vec<(Id, u32)> {
    let mut wanted = ml.div_ceil(BOTTLE_ML);
    let mut kept = Vec::new();
    for &(id, count) in dyes {
        if wanted == 0 {
            break;
        }
        let take = count.min(wanted);
        kept.push((id, take));
        wanted -= take;
    }
    kept
}

impl Bench {
    /// What the row does, with these bottles of Dye.
    fn job(&self, dyes: Vec<(Id, u32)>) -> Result<TailorJob, Unready> {
        let first = |kind: Kind| self.all(&[kind]).first().copied();
        if let Some((draft, _)) = &self.draft {
            return Ok(TailorJob::Make {
                draft: *draft,
                cloth: self.all(&[Kind::Cloth]),
                thread: first(Kind::Thread),
                fur: first(Kind::Fur),
                gold: first(Kind::Gold),
                dyes,
                potion: first(Kind::Potion),
            });
        }
        let inputs = self.all(&[Kind::Fibre, Kind::Thread, Kind::Cloth]);
        if inputs.is_empty() {
            return Err(Unready::NoInput);
        }
        Ok(TailorJob::Process {
            inputs,
            combed: self.combed,
            cloth: self.cloth,
            dyes,
            water: first(Kind::Water),
        })
    }

    /// The row as asked for with these bottles, run `count` times at
    /// `shop`'s bench if any.
    fn order_with(
        &self,
        count: u32,
        shop: &ShopNow,
        dyes: Vec<(Id, u32)>,
    ) -> Result<TailoringOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        Ok(TailoringOrder {
            steps: self.tools(),
            job: self.job(dyes)?,
            bench: shop.bench_at(),
            count,
        })
    }

    /// The order shown to a hireling: every bottle of Dye, its own pack
    /// checked by the server.
    pub(super) fn hireling_order(
        &self,
        count: u32,
        (carried, shop): (&Inventory, &ShopNow),
    ) -> Result<TailoringOrder, Unready> {
        self.order_with(count, shop, every_bottle(self, carried))
    }

    /// The order and its check: with every bottle of Dye first, then only
    /// as many as the bath needs.
    pub(super) fn checked_order(
        &self,
        count: u32,
        (carried, shop, skills): (&Inventory, &ShopNow, &Skills),
    ) -> Result<(TailoringOrder, TailorChecked), Unready> {
        let every = every_bottle(self, carried);
        let order = self.order_with(count, shop, every.clone())?;
        let check = |order: &TailoringOrder| {
            (carried.check_tailoring(order, &shop.tailorshop(), skills)).map_err(Unready::Refused)
        };
        let checked = check(&order)?;
        let ml = match &checked {
            TailorChecked::Process(process) => process.processed.dye_ml,
            TailorChecked::Make(made) => made.uses.dye_ml,
        };
        let needed = bottles_for(&every, ml);
        if needed == every {
            return Ok((order, checked));
        }
        let order = self.order_with(count, shop, needed)?;
        let checked = check(&order)?;
        Ok((order, checked))
    }

    /// What one run does with what is carried where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        shop: &ShopNow,
        skills: &Skills,
    ) -> Result<TailorChecked, Unready> {
        Ok(self.checked_order(1, (carried, shop, skills))?.1)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: a
    /// process once (its pieces are used up whole); a making as many times
    /// as its bottles last (the server stops when the cloth runs out).
    pub(super) fn most_runs(&self, carried: &Inventory, checked: Option<&TailorChecked>) -> u32 {
        let count = |id: Id| to_hand(carried, id).map_or(0, |item| item.count());
        let runs = match checked {
            None | Some(TailorChecked::Process(_)) => 1,
            Some(TailorChecked::Make(made)) => {
                let dye_runs = (made.dye_stacks.iter())
                    .map(|&(id, n)| count(id) / n.max(1))
                    .min();
                let single = (self.all(&[Kind::Water, Kind::Potion]).into_iter()).map(count);
                dye_runs
                    .into_iter()
                    .chain(single)
                    .min()
                    .unwrap_or(MOST_RUNS)
            }
        };
        runs.clamp(1, MOST_RUNS)
    }
}
