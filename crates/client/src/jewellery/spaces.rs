//! The drop spaces: the design's (a draft loaded from the Designs tab,
//! first among the first step's), and each step's input boxes
//! (`craft_panel::Inputs`), one kind of box taking what `limits` allows,
//! with a new empty one while there is room.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Inventory, Item};

use super::bench::{Bench, Kind};
use super::limits::{bench_ok, has_room, kind_of};
use crate::craft_panel::{Input, Refusal, swap};

/// One drop space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    /// The design, before the first step's boxes: loaded by Use on the
    /// Designs tab, never dropped on.
    Draft,
    /// The step's `n`th input box.
    Input(usize, usize),
}

/// Where what goes in boxes is found: what is carried and a Lapidary
/// Wheel's storage.
pub(super) type Sources<'a> = (&'a Inventory, &'a [Item]);

/// The boxes a step shows: those filled and one more while there is room.
pub(super) fn places(bench: &Bench, step: usize) -> Vec<Place> {
    let Some(station) = bench.steps.get(step) else {
        return Vec::new();
    };
    let shown = station.inputs.shown(has_room(station));
    (0..shown).map(|n| Place::Input(step, n)).collect()
}

/// What is in a box.
pub(super) fn in_place(bench: &Bench, place: Place) -> Option<Input<Kind>> {
    match place {
        Place::Draft => None,
        Place::Input(step, n) => bench.steps.get(step)?.inputs.get(n),
    }
}

/// What `id` would be in this space, or why it can't go: in a box, within
/// the limits as if it replaced what is there.
pub(super) fn fits(
    bench: &Bench,
    (carried, storage): Sources,
    place: Place,
    id: Id,
) -> Result<Input<Kind>, Refusal> {
    let Place::Input(step, n) = place else {
        return Err("Choose a design on the Designs tab, and press Use");
    };
    let kind = kind_of(carried, storage, id)?;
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
pub(super) fn drop_in(bench: &mut Bench, sources: Sources, place: Place, id: Id) -> bool {
    match fits(bench, sources, place, id) {
        Ok(input) => {
            put(bench, place, Some(input));
            true
        }
        Err(_) => false,
    }
}

/// Puts `input` in a space as it is, or empties it (the design's too).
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

/// The pictures for empty spaces, and for the tools drawn as icons: the
/// Lap, which is no item, and those whose items have no model yet
/// (jewellery plan PR 5 draws them).
#[derive(Resource)]
pub(super) struct SpaceIcons {
    pub(super) draft: Handle<Image>,
    pub(super) gems: Handle<Image>,
    /// By `Tool::index`; the default handle for a tool drawn as its item.
    pub(super) tools: [Handle<Image>; 8],
}

impl SpaceIcons {
    /// The icon a tool is drawn with, if it isn't drawn as its item.
    pub(super) fn of(&self, tool: shared::jewellery::Tool) -> &Handle<Image> {
        &self.tools[tool.index()]
    }
}

impl FromWorld for SpaceIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            draft: assets.load("icons/delapouite/scroll-quill.png"),
            gems: assets.load("icons/lorc/gems.png"),
            tools: [
                Handle::default(),
                Handle::default(),
                assets.load("icons/delapouite/stake-hammer.png"),
                assets.load("icons/delapouite/clamp.png"),
                assets.load("icons/delapouite/flint-spark.png"),
                assets.load("icons/delapouite/chisel.png"),
                assets.load("icons/lorc/crystal-shine.png"),
                assets.load("icons/delapouite/stone-wheel.png"),
            ],
        }
    }
}
