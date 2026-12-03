//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_leatherwork`) where the player
//! is working, and how many runs what is carried allows. A row of the Vat
//! alone tans the hide in its boxes with what goes in with it; a row of
//! tools makes the template from the leather in the boxes.

use shared::id::Id;
use shared::item::{Inventory, MadeAt};
use shared::leatherwork::{LeatherChecked, LeatherJob, LeatherRefused, LeatherworkOrder};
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
        let now = checking.now.ok_or(Unready::NoWorld)?;
        (carried.check_leatherwork(&order, &shop, checking.skills, &now)).map_err(Unready::Refused)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: a
    /// hide tans once; a making as many times as its smallest stack of
    /// leather, thread or metal lasts (the server stops when one runs out),
    /// a bottle a run.
    pub(super) fn most_runs(&self, carried: &Inventory, checked: Option<&LeatherChecked>) -> u32 {
        let count = |id: Id| to_hand(carried, id).map_or(0, |item| item.count());
        let runs = match checked {
            Some(LeatherChecked::Tan(_)) | None => 1,
            Some(LeatherChecked::Make(_)) => {
                let bottles = (self.all(Kind::Water).into_iter())
                    .chain(self.all(Kind::Finish))
                    .map(count)
                    .min();
                bottles.unwrap_or(MOST_RUNS)
            }
        };
        runs.clamp(1, MOST_RUNS)
    }
}
