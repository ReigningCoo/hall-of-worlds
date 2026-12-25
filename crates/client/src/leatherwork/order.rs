//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_leatherwork`) where the player
//! is working, and how many runs what is carried allows. A row of the Vat
//! alone tans the hide in its boxes with what goes in with it; a row of
//! tools makes the template from the leather in the boxes.

use shared::item::{Inventory, Item, ItemKind, MadeAt};
use shared::leatherwork::{
    LeatherChecked, LeatherJob, LeatherRefused, LeatherworkOrder, MakeChecked, part_uses,
};
use shared::skill::Skills;

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use crate::craft_panel::{no_waste, runs_in_a_row, take_count, take_grams};

/// The most runs one Start asks for.
pub(super) const MOST_RUNS: u32 = 99;

/// Why the row can't be run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unready {
    /// No steps.
    NoSteps,
    /// The Vat with tools: it tans alone.
    VatAlone,
    /// The Vat with no hide in its boxes.
    NoHide,
    /// Tools with no template.
    NoTemplate,
    /// No world (and its clock) yet.
    NoWorld,
    /// The rules refuse it.
    Refused(LeatherRefused),
}

/// What the check needs besides the row: where, the skills, the world's
/// time now (a hide's rot) and whether the Vat has room.
pub(super) struct Checking<'a> {
    pub(super) shop: &'a ShopNow,
    pub(super) skills: &'a Skills,
    pub(super) now: Option<MadeAt>,
    pub(super) vat_room: bool,
}

/// Takes what one making uses from what is carried, as the server does.
fn use_up(carried: &mut Inventory, run: &MakeChecked) {
    let uses = run.with_making(|making| part_uses(making, run.product, run.rolls));
    let Ok(uses) = uses else { return };
    for (part, used) in run.leather.iter().zip(&uses.leather) {
        take_grams(carried, part, *used);
    }
    if let Some(thread) = &run.thread {
        match thread.stock() {
            Some(_) => take_grams(carried, thread, no_waste(uses.thread)),
            // A sinew goes whole.
            None => take_count(carried, thread.id, 1),
        }
    }
    let metal = [
        (ItemKind::Buckle, run.product.buckles),
        (ItemKind::Rivets, uses.rivets),
    ];
    for (kind, mut wanted) in metal {
        for part in run.metal.iter().filter(|part| part.kind == kind) {
            let here = wanted.min(part.count());
            take_count(carried, part.id, here);
            wanted -= here;
        }
    }
    let bottles = (run.water.iter()).chain(run.finish.as_ref().map(|(_, id)| id));
    for &bottle in bottles {
        take_count(carried, bottle, 1);
    }
}

impl Bench {
    /// What the row does, or why it can't be run yet.
    fn job(&self) -> Result<LeatherJob, Unready> {
        if self.tans() {
            if self.steps.len() > 1 {
                return Err(Unready::VatAlone);
            }
            let hide = *self.all(Kind::Hide).first().ok_or(Unready::NoHide)?;
            // Oil tans as well as finishes.
            let mut agents = self.all(Kind::Agent);
            agents.extend(self.all(Kind::Finish));
            return Ok(LeatherJob::Tan {
                hide,
                agents,
                parchment: self.parchment,
            });
        }
        let (draft, _) = self.draft.as_ref().ok_or(Unready::NoTemplate)?;
        Ok(LeatherJob::Make {
            draft: *draft,
            leather: self.all(Kind::Leather),
            thread: self.all(Kind::Thread).first().copied(),
            metal: self.all(Kind::Metal),
            water: self.all(Kind::Water).first().copied(),
            finish: self.all(Kind::Finish).first().copied(),
        })
    }

    /// The row as asked for, run `count` times at `shop`'s Tannery or
    /// bench if any.
    pub(super) fn order(&self, count: u32, shop: &ShopNow) -> Result<LeatherworkOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        let job = self.job()?;
        let tans = matches!(job, LeatherJob::Tan { .. });
        Ok(LeatherworkOrder {
            steps: self.tools(),
            job,
            bench: shop.bench_at(tans),
            count,
        })
    }

    /// What one run does with what is carried where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        checking: &Checking,
    ) -> Result<LeatherChecked, Unready> {
        let order = self.order(1, checking.shop)?;
        let shop = match self.tans() {
            true => checking.shop.tanning(checking.vat_room),
            false => checking.shop.making(),
        };
        checking.now.ok_or(Unready::NoWorld)?;
        (carried.check_leatherwork(&order, &shop, checking.skills)).map_err(Unready::Refused)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: a
    /// hide tans once; as many makings as the leather, thread, metal and
    /// bottles give, each by its own roll (`craft_panel::runs_in_a_row`).
    pub(super) fn most_runs(
        &self,
        carried: &Inventory,
        checking: &Checking,
        checked: Option<&LeatherChecked>,
    ) -> u32 {
        let Some(first @ LeatherChecked::Make(_)) = checked else {
            return 1;
        };
        let check = |left: &Inventory| self.check(left, checking).ok();
        runs_in_a_row(carried.clone(), first, MOST_RUNS, check, |left, run| {
            if let LeatherChecked::Make(run) = run {
                use_up(left, run);
            }
        })
    }
}
