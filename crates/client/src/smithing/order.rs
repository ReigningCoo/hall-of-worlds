//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_smithing`) where the player is
//! smithing, and how many runs what is carried allows. What the order works
//! on follows from the row: with a pattern, a blank in a box is finished
//! into it, else an ingot is shaped into its blank; with none, a Weld step
//! welds two ingots, else a Found step alloys them (or iron with kindling).

use shared::item::Inventory;
use shared::skill::Skills;
use shared::smithing::{
    Hilt, OrderRefused, SmithChecked, SmithInputs, SmithWork, SmithingOrder, Step,
};

use super::bench::{Bench, Kind};
use super::here::SmithyNow;
use crate::craft_panel::{runs_in_a_row, take_grams};

/// The most runs one Start asks for.
pub(super) const MOST_RUNS: u32 = 99;

/// Why the row can't be run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unready {
    /// No steps.
    NoSteps,
    /// A pattern, but no ingot or blank in a box.
    NoMetal,
    /// No pattern, and no Weld or Found step.
    NoWork,
    /// Welding without two ingots in the boxes.
    NeedsTwo,
    /// The rules refuse it.
    Refused(OrderRefused),
}

impl Bench {
    /// What the row works on, or why it can't be run yet.
    fn work(&self) -> Result<SmithWork, Unready> {
        let ingots = self.all(Kind::Ingot);
        if let Some((draft, _)) = &self.draft {
            if let Some(&piece) = self.all(Kind::Blank).first() {
                let quench = self.all(Kind::Quench).first().copied();
                let copy = self.all(Kind::Key).first().copied();
                let hilt = Hilt {
                    wood: self.all(Kind::Wood).first().copied(),
                    leather: self.all(Kind::Leather).first().copied(),
                    rivets: self.all(Kind::Rivets).first().copied(),
                };
                return Ok(SmithWork::Finish {
                    piece,
                    draft: *draft,
                    quench,
                    copy,
                    hilt,
                });
            }
            let ingot = *ingots.first().ok_or(Unready::NoMetal)?;
            return Ok(SmithWork::Shape {
                ingot,
                draft: *draft,
            });
        }
        if self.has(Step::Weld) {
            let [a, b] = ingots[..] else {
                return Err(Unready::NeedsTwo);
            };
            return Ok(SmithWork::Weld {
                a,
                b,
                folds: self.folds,
            });
        }
        if self.has(Step::Found) {
            let a = *ingots.first().ok_or(Unready::NoMetal)?;
            let kindling = self.all(Kind::Kindling).first().copied();
            return Ok(SmithWork::Alloy {
                a,
                b: ingots.get(1).copied(),
                kindling,
            });
        }
        Err(Unready::NoWork)
    }

    /// The row as asked for, run `count` times at the Forge at `bench` if
    /// any; `Unready` while it has no steps, or nothing to work on.
    pub(super) fn order(
        &self,
        count: u32,
        bench: Option<(i64, i64)>,
    ) -> Result<SmithingOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        Ok(SmithingOrder {
            steps: self.kinds(),
            work: self.work()?,
            bench,
            count,
        })
    }

    /// What one run does with what is carried where the player smiths, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        smithy: &SmithyNow,
        skills: &Skills,
    ) -> Result<SmithChecked, Unready> {
        let order = self.order(1, smithy.bench_at())?;
        (carried.check_smithing(&order, &smithy.smithy(), skills)).map_err(Unready::Refused)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: as
    /// many blanks as the ingot gives, each by its own roll
    /// (`craft_panel::runs_in_a_row`); a blank is finished, and ingots
    /// welded or alloyed, once.
    pub(super) fn most_runs(
        &self,
        (carried, smithy, skills): (&Inventory, &SmithyNow, &Skills),
        checked: Option<&SmithChecked>,
    ) -> u32 {
        let Some(checked) = checked else { return 1 };
        let SmithInputs::Shape { .. } = &checked.inputs else {
            return 1;
        };
        let check = |left: &Inventory| self.check(left, smithy, skills).ok();
        let take = |left: &mut Inventory, run: &SmithChecked| {
            if let SmithInputs::Shape { ingot, used, .. } = &run.inputs {
                take_grams(left, ingot, *used);
            }
        };
        runs_in_a_row(carried.clone(), checked, MOST_RUNS, check, take)
    }
}
