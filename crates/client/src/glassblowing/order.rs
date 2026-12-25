//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_glassblowing`) where the player
//! is working, and how many runs what is carried allows. A row with the
//! Glass Pot melts what is in its boxes into glass; a row of the other tools
//! blows the form from the piece of glass in its boxes.

use shared::glassblowing::{GlassChecked, GlassJob, GlassOrderRefused, GlassblowingOrder};
use shared::item::{Inventory, ItemKind};
use shared::skill::Skills;

use super::bench::{Bench, Kind};
use super::here::WorksNow;
use super::limits::to_hand;
use crate::craft_panel::{runs_in_a_row, take_grams};

/// The most runs one Start asks for.
pub(super) const MOST_RUNS: u32 = 99;

/// Why the row can't be run yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unready {
    /// No steps.
    NoSteps,
    /// The Glass Pot with other tools: it melts alone.
    PotAlone,
    /// Blowing tools with no form.
    NoForm,
    /// Blowing with Sand, Lime, a flux or a colourant in the boxes.
    MeltOnly,
    /// Blowing with no glass, or more than one piece.
    OneGlass,
    /// The rules refuse it.
    Refused(GlassOrderRefused),
}

impl Bench {
    /// How many items the stacks of `kind` in the boxes hold.
    fn counted(&self, carried: &Inventory, kind: Kind) -> u32 {
        (self.all(kind).into_iter())
            .filter_map(|id| to_hand(carried, id))
            .map(|item| item.count())
            .sum()
    }

    /// What the row does, or why it can't be run yet.
    fn job(&self, carried: &Inventory) -> Result<GlassJob, Unready> {
        if self.melts() {
            if self.steps.len() > 1 {
                return Err(Unready::PotAlone);
            }
            return Ok(GlassJob::Melt {
                sand: self.counted(carried, Kind::Sand),
                lime: self.counted(carried, Kind::Lime),
                flux: self.all(Kind::Flux).first().copied(),
                cullet: self.all(Kind::Glass),
                colourant: self.all(Kind::Colourant).first().copied(),
            });
        }
        let (draft, _) = self.draft.as_ref().ok_or(Unready::NoForm)?;
        let melt_only = [Kind::Sand, Kind::Lime, Kind::Flux, Kind::Colourant];
        if melt_only.into_iter().any(|kind| !self.all(kind).is_empty()) {
            return Err(Unready::MeltOnly);
        }
        let [glass] = self.all(Kind::Glass)[..] else {
            return Err(Unready::OneGlass);
        };
        Ok(GlassJob::Blow {
            draft: *draft,
            steps: self.tools(),
            glass,
            mould: self.mould,
        })
    }

    /// The row as asked for, run `count` times at `works`' furnace if any.
    pub(super) fn order(
        &self,
        count: u32,
        carried: &Inventory,
        works: &WorksNow,
    ) -> Result<GlassblowingOrder, Unready> {
        if self.steps.is_empty() {
            return Err(Unready::NoSteps);
        }
        Ok(GlassblowingOrder {
            job: self.job(carried)?,
            bench: works.bench_at(),
            count,
        })
    }

    /// What one run does with what is carried where the player works, or
    /// why not.
    pub(super) fn check(
        &self,
        carried: &Inventory,
        works: &WorksNow,
        skills: &Skills,
    ) -> Result<GlassChecked, Unready> {
        let order = self.order(1, carried, works)?;
        (carried.check_glassblowing(&order, &works.glassworks(), skills)).map_err(Unready::Refused)
    }

    /// How many runs what is carried is enough for, 1 to `MOST_RUNS`: a
    /// melt as often as the carried Sand gives its batch (the server stops
    /// when the flux or anything else runs out); as many blowings as the
    /// piece of glass gives, each by its own roll
    /// (`craft_panel::runs_in_a_row`).
    pub(super) fn most_runs(
        &self,
        (carried, works, skills): (&Inventory, &WorksNow, &Skills),
        checked: Option<&GlassChecked>,
    ) -> u32 {
        let runs = match checked {
            None => 1,
            Some(GlassChecked::Melt { parts, .. }) if parts.sand > 0 => {
                carried.count_of(ItemKind::Sand) / parts.sand
            }
            Some(GlassChecked::Melt { .. }) => 1,
            Some(first @ GlassChecked::Blow { .. }) => runs_in_a_row(
                carried.clone(),
                first,
                MOST_RUNS,
                |left| self.check(left, works, skills).ok(),
                |left, run| {
                    if let GlassChecked::Blow { parts, used, .. } = run {
                        take_grams(left, &parts.glass, *used);
                    }
                },
            ),
        };
        runs.clamp(1, MOST_RUNS)
    }
}
