//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_woodwork`) where the player is
//! working, and how many runs what is to hand allows.

use shared::cask::Toast;
use shared::craft::MaterialUse;
use shared::id::Id;
use shared::item::{Inventory, ItemKind};
use shared::skill::Skills;
use shared::woodwork::{Fit, WoodChecked, WoodRefused, WoodworkOrder, Work, part_uses};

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
    /// Nothing to process: no plan, and no log or piece in a box.
    NoWood,
    /// The rules refuse it.
    Refused(WoodRefused),
}

impl Bench {
    /// The row as asked for, run `count` times at the Workbench at `bench`
    /// if any; `Unready` while it has no steps, or neither a plan nor wood.
    pub(super) fn order(
        &self,
        count: u32,
        bench: Option<(i64, i64)>,
    ) -> Result<WoodworkOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        let wood = self.all(Kind::Wood);
        let work = match &self.draft {
            Some((draft, _)) => Work::Make {
                draft: *draft,
                parts: wood,
                metal: self.all(Kind::Metal),
                finish: self.all(Kind::Finish).first().copied(),
                // Chosen for a cask, it stays chosen: nothing else is toasted.
                toast: match draft.kind {
                    ItemKind::Cask => self.toast,
                    _ => Toast::Untoasted,
                },
            },
            None => Work::Process {
                input: *wood.first().ok_or(Unready::NoWood)?,
                rive_into: self.rive_into,
            },
        };
        Ok(WoodworkOrder {
            steps: self.steps.iter().map(|station| station.tool).collect(),
            work,
            bench,
            count,
        })
    }

    /// What one run does with what is to hand where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        shop: &ShopNow,
        skills: &Skills,
    ) -> Result<WoodChecked, Unready> {
        let order = self.order(1, shop.bench_at())?;
        (carried.check_woodwork(&order, &shop.workshop(), skills)).map_err(Unready::Refused)
    }

    /// How many runs what is to hand is enough for, 1 to `MOST_RUNS`: a
    /// log or piece processed a run, each part's grams over what a run
    /// takes of it, a bottle of finish a run.
    pub(super) fn most_runs(
        &self,
        carried: &Inventory,
        shop: &ShopNow,
        checked: Option<&WoodChecked>,
    ) -> u32 {
        let count = |id: Id| to_hand(carried, shop, id).map_or(0, |item| item.count());
        let mut runs: Vec<u32> = self.all(Kind::Finish).into_iter().map(count).collect();
        match checked {
            Some(WoodChecked::Process(checked)) => runs.push(count(checked.input.id)),
            Some(WoodChecked::Make(checked)) => {
                let uses =
                    checked.with_making(|making| part_uses(making, checked.product, checked.rolls));
                let have = |at: usize| {
                    checked
                        .parts
                        .get(at)
                        .and_then(|part| part.stock())
                        .map_or(0, |s| s.grams)
                };
                for (at, used) in uses.unwrap_or_default().iter().enumerate() {
                    runs.push(have(at) / MaterialUse::taken(*used).max(1));
                }
                for part in &checked.metal {
                    let uses = Fit::of(part).map_or(1, |fit| checked.product.uses_of(fit));
                    runs.push(part.count() / uses.max(1));
                }
            }
            None => {}
        }
        runs.into_iter().min().unwrap_or(1).clamp(1, MOST_RUNS)
    }
}
