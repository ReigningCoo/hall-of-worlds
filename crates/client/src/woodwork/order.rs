//! The row on the panel as an order for the server, what one run does by
//! the server's own check (`Inventory::check_woodwork`) where the player is
//! working, and how many runs what is to hand allows.

use shared::cask::Toast;
use shared::craft::{Taken, take_material};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};
use shared::skill::Skills;
use shared::woodwork::{
    Fit, MakeChecked, WoodChecked, WoodRefused, WoodworkOrder, Work, part_uses,
};

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use super::limits::to_hand;
use crate::craft_panel::{no_waste, runs_in_a_row, take_count, take_grams};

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
    /// log or piece processed a run; as many makings as the wood, metal
    /// parts and finish give, each by its own roll
    /// (`craft_panel::runs_in_a_row`).
    pub(super) fn most_runs(
        &self,
        (carried, shop, skills): (&Inventory, &ShopNow, &Skills),
        checked: Option<&WoodChecked>,
    ) -> u32 {
        match checked {
            None => 1,
            Some(WoodChecked::Process(checked)) => {
                let pieces = to_hand(carried, shop, checked.input.id);
                pieces.map_or(1, |item| item.count().clamp(1, MOST_RUNS))
            }
            Some(first @ WoodChecked::Make(_)) => runs_in_a_row(
                (carried.clone(), shop.clone()),
                first,
                MOST_RUNS,
                |(carried, shop)| self.check(carried, shop, skills).ok(),
                |(carried, shop), run| {
                    if let WoodChecked::Make(run) = run {
                        use_up(carried, &mut shop.lying, run);
                    }
                },
            ),
        }
    }
}

/// Takes what one making uses from what is carried and `lying` in reach, as
/// the server does.
fn use_up(carried: &mut Inventory, lying: &mut Vec<Item>, run: &MakeChecked) {
    let uses = run.with_making(|making| part_uses(making, run.product, run.rolls));
    for (part, used) in run.gathered.iter().zip(&uses.unwrap_or_default()) {
        for (piece, grams) in part.taking(used.taken()) {
            if carried.carried_piece(piece.id).is_some() {
                take_grams(carried, piece, no_waste(grams));
            } else {
                take_lying(lying, piece, grams);
            }
        }
    }
    for part in &run.metal {
        let count = Fit::of(part).map_or(1, |fit| run.product.uses_of(fit));
        take_count(carried, part.id, count);
    }
    if let Some((_, bottle)) = &run.finish {
        take_count(carried, *bottle, 1);
    }
}

/// Takes `grams` of `piece` where it lies.
fn take_lying(lying: &mut Vec<Item>, piece: &Item, grams: u32) {
    let mut left = piece.clone();
    let taken = take_material(&mut left, no_waste(grams), Id::stand_in(0));
    let Some(at) = lying.iter().position(|item| item.id == piece.id) else {
        return;
    };
    match taken {
        Some(Taken::Whole) => drop(lying.remove(at)),
        Some(Taken::Cut(_)) => lying[at] = left,
        None => {}
    }
}
