//! A formula loaded onto the bench by the Codex's Make (crafting panels plan
//! PR 6): its steps placed, each asking for its inputs by kind
//! (`Station::wanted`, the source by its form in `Bench::wanted_source`),
//! filled from matching carried stacks. Whatever is still missing is a
//! ghost (`craft_panel::ghosts`): a faint red picture among the step's boxes,
//! and Start stays off while any is left. Ghosts fill themselves when what
//! they want is picked up, take a matching stack dropped on them, and a
//! click or tap on one gives up on it.

use shared::alchemy::{Formula, Wanted};
use shared::id::Id;
use shared::item::{Inventory, Item};

use super::bench::{Bench, Station};
use super::limits::{kind_in, station_ok};
use crate::craft_panel::{Ghost, Input, Wants, ghosts};

impl Wants for Wanted {
    fn amount(&self) -> u32 {
        1
    }

    fn takes(&self, item: &Item) -> bool {
        Wanted::takes(self, item)
    }
}

impl Station {
    /// What of `wanted` is not put in yet.
    pub(super) fn ghosts(&self, carried: &Inventory) -> Vec<Ghost> {
        let put: Vec<(Id, u32)> = (self.inputs.0.iter()).map(|i| (i.id, i.amount)).collect();
        ghosts(&self.wanted, &put, carried, |_, _| 0)
    }
}

impl Bench {
    /// Clears the bench and lays `formula` on it, filled from what is
    /// carried.
    pub(super) fn load(&mut self, formula: &Formula, carried: &Inventory) {
        self.clear();
        self.steps = (formula.steps.iter())
            .map(|step| Station {
                wanted: step.wanted(),
                ..Station::new(step.apparatus())
            })
            .collect();
        self.wanted_source = formula.source.as_ref().map(|stored| stored.form);
        self.count = 1;
        self.top_up(carried);
    }

    /// Whether a loaded formula's source is still missing.
    pub(super) fn source_missing(&self) -> bool {
        self.wanted_source.is_some() && self.source.is_none()
    }

    /// Whether anything a loaded formula asks for is still missing.
    pub(super) fn missing_any(&self, carried: &Inventory) -> bool {
        self.source_missing() || (self.steps.iter()).any(|step| !step.ghosts(carried).is_empty())
    }

    /// Fills every ghost it can from what is carried; whether anything went
    /// in.
    pub(super) fn top_up(&mut self, carried: &Inventory) -> bool {
        let mut changed = false;
        if let (Some(form), None) = (self.wanted_source, self.source)
            && let Some(stack) = carried.source_stacks(form).first()
        {
            self.source = Some(stack.id);
            changed = true;
        }
        for step in 0..self.steps.len() {
            for ghost in self.steps[step].ghosts(carried) {
                changed |= self.fill(carried, (step, ghost), None);
            }
        }
        if changed {
            self.made = None;
        }
        changed
    }

    /// A stack dropped on the step's `n`th ghost: in, if it gives it.
    pub(super) fn drop_on_ghost(&mut self, carried: &Inventory, (step, n): (usize, usize), id: Id) {
        let ghost = (self.steps.get(step)).and_then(|s| s.ghosts(carried).get(n).copied());
        if let Some(ghost) = ghost
            && self.fill(carried, (step, ghost), Some(id))
        {
            self.made = None;
        }
    }

    /// A click or tap on the step's `n`th ghost: make it without.
    pub(super) fn give_up(&mut self, carried: &Inventory, (step, n): (usize, usize)) {
        let Some(station) = self.steps.get(step) else {
            return;
        };
        if let Some(ghost) = station.ghosts(carried).get(n) {
            let input = ghost.input;
            self.steps[step].wanted.remove(input);
            self.made = None;
        }
    }

    /// Whether the carried stack `id` can fill the step's `n`th ghost.
    pub(super) fn ghost_takes(
        &self,
        carried: &Inventory,
        (step, n): (usize, usize),
        id: Id,
    ) -> bool {
        let mut after = self.steps.clone();
        let Some(ghost) = (after.get(step)).and_then(|s| s.ghosts(carried).get(n).copied()) else {
            return false;
        };
        put_in(&mut after[step], carried, ghost, id, &self.uses())
    }

    /// Puts a carried stack giving the ghost's input into a new box of its
    /// step: `only` that one, or the first that fits.
    fn fill(
        &mut self,
        carried: &Inventory,
        (step, ghost): (usize, Ghost),
        only: Option<Id>,
    ) -> bool {
        let wanted = &self.steps[step].wanted[ghost.input];
        let ids: Vec<Id> = match only {
            Some(id) => vec![id],
            None => (carried.formula_stacks(wanted).iter())
                .map(|stack| stack.id)
                .collect(),
        };
        let uses = self.uses();
        ids.into_iter()
            .any(|id| put_in(&mut self.steps[step], carried, ghost, id, &uses))
    }

    /// How many of each stack one run uses, as the bench stands.
    fn uses(&self) -> Vec<(Id, u32)> {
        let mut uses: Vec<(Id, u32)> = Vec::new();
        for id in self.stacks() {
            match uses.iter_mut().find(|(used, _)| *used == id) {
                Some((_, count)) => *count += 1,
                None => uses.push((id, 1)),
            }
        }
        uses
    }
}

/// Puts the carried stack `id` into a new box of `station` for `ghost`, if
/// it gives what is wanted, isn't worn, has one more to spare than the bench
/// uses, and keeps to the step's limits; whether it went in.
fn put_in(
    station: &mut Station,
    carried: &Inventory,
    ghost: Ghost,
    id: Id,
    uses: &[(Id, u32)],
) -> bool {
    let wanted = &station.wanted[ghost.input];
    let Some(stack) = carried.find(id).filter(|_| !carried.is_worn(id)) else {
        return false;
    };
    let used = uses.iter().find(|(used, _)| *used == id).map_or(0, |u| u.1);
    if !wanted.takes(stack.top()) || stack.count() <= used {
        return false;
    }
    let Ok(kind) = kind_in(station.apparatus, carried, id) else {
        return false;
    };
    let mut after = station.clone();
    let input = Input {
        id,
        amount: 1,
        kind,
    };
    after.inputs.set(usize::MAX, Some(input));
    if station_ok(&after).is_err() {
        return false;
    }
    *station = after;
    true
}
