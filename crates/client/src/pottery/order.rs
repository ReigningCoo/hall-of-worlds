//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_pottery`) where the player is
//! working, and how many runs what is carried allows. A row of forming's
//! tools (Wedging Wire, wheel, Turning Tool) throws the form from the clay
//! in its boxes; a row with the Kiln fires the Greenware in its boxes.

use shared::item::{Inventory, ItemKind};
use shared::pottery::{PotChecked, PotJob, PotOrderRefused, PotteryOrder};
use shared::skill::Skills;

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
    /// No form loaded.
    NoForm,
    /// Forming with no clay in its boxes.
    NoClay,
    /// Firing with no Greenware in its boxes.
    NoGreenware,
    /// What goes with forming on a firing's row, or the other way round.
    OtherInputs,
    /// The rules refuse it.
    Refused(PotOrderRefused),
}

impl Bench {
    /// What the row does, or why it can't be run yet. A forming's temper is
    /// all of its kind carried: `settle` brings it down to what a run takes.
    fn job(&self, carried: &Inventory) -> Result<PotJob, Unready> {
        let has = |kind: Kind| !self.all(kind).is_empty();
        if self.fires() {
            if has(Kind::Clay) || has(Kind::Sand) || has(Kind::Grog) {
                return Err(Unready::OtherInputs);
            }
            let greenware = *self
                .all(Kind::Greenware)
                .first()
                .ok_or(Unready::NoGreenware)?;
            return Ok(PotJob::Fire {
                greenware,
                glaze: self.all(Kind::Glaze).first().copied(),
                colourant: self.all(Kind::Colourant).first().copied(),
            });
        }
        if has(Kind::Greenware) || has(Kind::Glaze) || has(Kind::Colourant) {
            return Err(Unready::OtherInputs);
        }
        let clay = *self.all(Kind::Clay).first().ok_or(Unready::NoClay)?;
        let carried_of = |kind: Kind, item: ItemKind| match has(kind) {
            true => carried.count_of(item),
            false => 0,
        };
        Ok(PotJob::Form {
            clay,
            sand: carried_of(Kind::Sand, ItemKind::Sand),
            grog: carried_of(Kind::Grog, ItemKind::Grog),
        })
    }

    /// The row as asked for, run `count` times at `shop`'s bench if any.
    pub(super) fn order(
        &self,
        count: u32,
        shop: &ShopNow,
        carried: &Inventory,
    ) -> Result<PotteryOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        let (draft, _) = self.draft.as_ref().ok_or(Unready::NoForm)?;
        Ok(PotteryOrder {
            draft: *draft,
            steps: self.tools(),
            job: self.job(carried)?,
            bench: shop.bench,
            count,
        })
    }

    /// What one run does with what is carried where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        shop: &ShopNow,
        skills: &Skills,
    ) -> Result<PotChecked, Unready> {
        let order = self.order(1, shop, carried)?;
        (carried.check_pottery(&order, &shop.potshop(), skills)).map_err(Unready::Refused)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: a
    /// Greenware pot fires once; a forming as many times as its clay and
    /// temper last.
    pub(super) fn most_runs(&self, carried: &Inventory, checked: Option<&PotChecked>) -> u32 {
        let runs = match checked {
            Some(PotChecked::Form { used, .. }) => {
                let clay = (self.all(Kind::Clay).first())
                    .and_then(|&id| to_hand(carried, id))
                    .and_then(|item| item.stock())
                    .map_or(0, |stock| stock.grams);
                let by_clay = clay / used.clay.taken().max(1);
                let temper = match (self.all(Kind::Sand).is_empty(), used.temper) {
                    (_, 0) => MOST_RUNS,
                    (false, each) => carried.count_of(ItemKind::Sand) / each,
                    (true, each) => carried.count_of(ItemKind::Grog) / each,
                };
                by_clay.min(temper)
            }
            Some(PotChecked::Fire { .. }) | None => 1,
        };
        runs.clamp(1, MOST_RUNS)
    }
}

/// Brings a forming's temper down to what one run takes (the server checks
/// each run against it, so all of it carried would stop the second).
pub(super) fn settle(order: &mut PotteryOrder, checked: &PotChecked) {
    let (PotJob::Form { sand, grog, .. }, PotChecked::Form { used, .. }) =
        (&mut order.job, checked)
    else {
        return;
    };
    if *sand > 0 {
        *sand = used.temper;
    }
    if *grog > 0 {
        *grog = used.temper;
    }
}
