//! The drop spaces: the plan's (a draft loaded from the Plans tab, first
//! among the first step's), and each step's input boxes
//! (`craft_panel::Inputs`), one kind of box taking wood or a finish within
//! `limits`, with a new empty one while there is room.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::Inventory;

use super::bench::{Bench, Kind};
use super::here::ShopNow;
use super::limits::{bench_ok, has_room, kind_of};
use crate::craft_panel::{Input, Refusal, swap};

/// One drop space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    /// The plan, before the first step's boxes: loaded by Use on the Plans
    /// tab, never dropped on.
    Draft,
    /// The step's `n`th input box.
    Input(usize, usize),
}

/// The boxes a step shows: those filled and one more while there is room.
pub(super) fn places(bench: &Bench, step: usize) -> Vec<Place> {
    let Some(station) = bench.steps.get(step) else {
        return Vec::new();
    };
    let shown = station.inputs.shown(has_room(bench, station));
    (0..shown).map(|n| Place::Input(step, n)).collect()
}

/// What is in a box.
pub(super) fn in_place(bench: &Bench, place: Place) -> Option<Input<Kind>> {
    match place {
        Place::Draft => None,
        Place::Input(step, n) => bench.steps.get(step)?.inputs.get(n),
    }
}

/// What `id` would be in this space, or why it can't go: in a box, wood or
/// a finish within the limits as if it replaced what is there.
pub(super) fn fits(
    bench: &Bench,
    (carried, shop): (&Inventory, &ShopNow),
    place: Place,
    id: Id,
) -> Result<Input<Kind>, Refusal> {
    let Place::Input(step, n) = place else {
        return Err("Choose a plan on the Plans tab, and press Use");
    };
    let kind = kind_of(carried, shop, id)?;
    let input = Input {
        id,
        amount: 1,
        kind,
    };
    let mut steps = bench.steps.clone();
    steps
        .get_mut(step)
        .ok_or("No such step")?
        .inputs
        .set(n, Some(input));
    bench_ok(&steps)?;
    Ok(input)
}

/// Puts `id` in a box if it fits; whether anything changed.
pub(super) fn drop_in(
    bench: &mut Bench,
    to_hand: (&Inventory, &ShopNow),
    place: Place,
    id: Id,
) -> bool {
    match fits(bench, to_hand, place, id) {
        Ok(input) => {
            put(bench, place, Some(input));
            true
        }
        Err(_) => false,
    }
}

/// Puts `input` in a space as it is, or empties it (the plan's too).
pub(super) fn put(bench: &mut Bench, place: Place, input: Option<Input<Kind>>) {
    bench.made = None;
    match place {
        Place::Draft => bench.draft = None,
        Place::Input(step, n) => {
            if let Some(station) = bench.steps.get_mut(step) {
                station.inputs.set(n, input);
            }
        }
    }
}

/// What dragging box `from` onto box `to` would do: the two swap, or why
/// not.
pub(super) fn swap_fits(
    bench: &Bench,
    (from, to): ((usize, usize), (usize, usize)),
) -> Result<(Input<Kind>, Option<Input<Kind>>), Refusal> {
    let station = |step: usize| bench.steps.get(step).ok_or("No such step");
    let moved = station(from.0)?.inputs.get(from.1).ok_or("Nothing there")?;
    let back = station(to.0)?.inputs.get(to.1);
    let mut steps = bench.steps.clone();
    swap(&mut steps, |s| &mut s.inputs, (from, to), (moved, back));
    bench_ok(&steps)?;
    Ok((moved, back))
}

/// Swaps two boxes if they may be (`swap_fits`); whether they were.
pub(super) fn swap_boxes(bench: &mut Bench, (from, to): ((usize, usize), (usize, usize))) -> bool {
    let Ok(contents) = swap_fits(bench, (from, to)) else {
        return false;
    };
    swap(&mut bench.steps, |s| &mut s.inputs, (from, to), contents);
    bench.made = None;
    true
}

/// The faint pictures in empty spaces, saying what each is for.
#[derive(Resource)]
pub(super) struct SpaceIcons {
    pub(super) draft: Handle<Image>,
    pub(super) wood: Handle<Image>,
}

impl FromWorld for SpaceIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            draft: assets.load("icons/delapouite/scroll-quill.png"),
            wood: assets.load("icons/delapouite/log.png"),
        }
    }
}
