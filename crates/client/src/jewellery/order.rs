//! The process on the panel as an order for the server, what one run does
//! by the server's own check (`Inventory::check_jewellery`) where the
//! player is working, and how many runs what is carried allows. Each row
//! works the piece in its own steps' boxes; cut stones go to the Burnisher
//! to set, the abrasive and cut to the Lap, a potion to the last Burnisher.

use shared::item::Inventory;
use shared::jewellery::{JewelChecked, JewelJob, JewelOrderRefused, JewelleryOrder, Row, Tool};
use shared::skill::Skills;

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use crate::craft_panel::{runs_in_a_row, take_count, take_grams};

/// The most runs one Start asks for.
pub(super) const MOST_RUNS: u32 = 99;

/// Why the process can't be run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unready {
    /// No steps.
    NoSteps,
    /// The rules refuse it.
    Refused(JewelOrderRefused),
}

impl Bench {
    /// The process as asked for, run `count` times at `shop`'s bench if
    /// any.
    pub(super) fn order(&self, count: u32, shop: &ShopNow) -> Result<JewelleryOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        let first = |kind: Kind| self.all(&[kind]).first().copied();
        Ok(JewelleryOrder {
            steps: self.tools(),
            draft: self.draft.as_ref().map(|(draft, _)| *draft),
            top: self.piece_of(Row::Top),
            bottom: self.piece_of(Row::Bottom),
            gems: self.all(&[Kind::Gem]),
            abrasive: first(Kind::Abrasive),
            cut: self.has(Tool::Lap).then_some(self.cut),
            potion: first(Kind::Potion),
            bench: shop.bench_at(),
            count,
        })
    }

    /// The order and its check.
    pub(super) fn checked_order(
        &self,
        count: u32,
        (carried, shop, skills): (&Inventory, &ShopNow, &Skills),
    ) -> Result<(JewelleryOrder, JewelChecked), Unready> {
        let order = self.order(count, shop)?;
        let checked = (carried.check_jewellery(&order, &shop.jewelshop(), skills))
            .map_err(Unready::Refused)?;
        Ok((order, checked))
    }

    /// What one run does with what is carried where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        shop: &ShopNow,
        skills: &Skills,
    ) -> Result<JewelChecked, Unready> {
        Ok(self.checked_order(1, (carried, shop, skills))?.1)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: once
    /// for anything used up whole (a blank, a cord, a rough gem, a piece
    /// reset, stones set); else as many as each ingot's metal and the
    /// potions give, each by its own roll (`craft_panel::runs_in_a_row`).
    pub(super) fn most_runs(
        &self,
        (carried, shop, skills): (&Inventory, &ShopNow, &Skills),
        checked: Option<&JewelChecked>,
    ) -> u32 {
        let Some(checked) = checked else {
            return 1;
        };
        let JewelJob::Make { .. } = checked.job else {
            return 1;
        };
        let whole = [Kind::Blank, Kind::Cord, Kind::Rough, Kind::Piece, Kind::Gem];
        if !self.all(&whole).is_empty() {
            return 1;
        }
        let check = |left: &Inventory| self.check(left, shop, skills).ok();
        let take = |left: &mut Inventory, run: &JewelChecked| {
            let rows = [(&run.top, run.uses.top), (&run.bottom, run.uses.bottom)];
            for (piece, used) in rows {
                if let (Some(piece), Some(used)) = (piece, used) {
                    take_grams(left, piece, used);
                }
            }
            if let Some((_, bottle)) = &run.potion {
                take_count(left, *bottle, 1);
            }
        };
        runs_in_a_row(carried.clone(), checked, MOST_RUNS, check, take)
    }
}
