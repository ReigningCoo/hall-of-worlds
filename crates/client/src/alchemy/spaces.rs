//! The drop spaces: the source's, and each step's input boxes
//! (`craft_panel::Inputs`, crafting panels plan PR 4): one kind of box
//! taking anything the apparatus uses (a Mortar's herbs and an oil or pure
//! alcohol, a Retort's liquids and a solid, an Alembic's drink or pure
//! alcohol, a Filter's Powder), with a new empty one while there is room.
//! What each takes and its limits are in `limits`; a loaded formula's
//! ghosts (`ghosts`) come after them.

use bevy::prelude::*;
use shared::alchemy::Apparatus;
use shared::id::Id;
use shared::item::Inventory;

use super::bench::{Bench, Kind, Station};
use super::limits::{has_room, kind_in, station_ok};
use crate::craft_panel::{Input, Refusal, swap};

/// The most herb boxes a Mortar takes (the rules' own, for formulas too).
pub(super) use shared::alchemy::MOST_HERBS;

/// One drop space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    /// A Paste, Ointment or Powder to start from, before the first step.
    Source,
    /// The step's `n`th input box.
    Input(usize, usize),
    /// The step's `n`th ghost: what a loaded formula still asks for.
    Ghost(usize, usize),
}

/// The boxes a step shows: those filled and one more while there is room;
/// a Crucible and a Pelican none.
pub(super) fn places(step: usize, station: &Station) -> Vec<Place> {
    let shown = station.inputs.shown(has_room(station));
    (0..shown).map(|n| Place::Input(step, n)).collect()
}

/// The ghosts a step shows, after its boxes.
pub(super) fn ghost_places(step: usize, station: &Station, carried: &Inventory) -> Vec<Place> {
    let ghosts = station.ghosts(carried).len();
    (0..ghosts).map(|n| Place::Ghost(step, n)).collect()
}

/// What is in a drop space.
pub(super) fn in_place(bench: &Bench, place: Place) -> Option<Id> {
    match place {
        Place::Source => bench.source,
        Place::Input(step, n) => Some(bench.steps.get(step)?.inputs.get(n)?.id),
        Place::Ghost(..) => None,
    }
}

/// What the carried stack `id` would be in this space, or why it can't go:
/// a Paste, Ointment or Powder as the source; in a box, whatever the
/// apparatus uses, within its limits as if it replaced what is there.
pub(super) fn fits(
    bench: &Bench,
    carried: &Inventory,
    place: Place,
    id: Id,
) -> Result<Option<Input<Kind>>, Refusal> {
    if carried.is_worn(id) {
        return Err("Take it off first");
    }
    let stack = carried.find(id).ok_or("Not carried")?;
    if let Place::Ghost(step, n) = place {
        return match bench.ghost_takes(carried, (step, n), id) {
            true => Ok(None),
            false => Err("That isn't what is missing here, or it won't fit"),
        };
    }
    let Place::Input(step, n) = place else {
        return match stack.top().mixture() {
            Some(_) => Ok(None),
            None => Err("Only a Paste, Ointment or Powder to start from"),
        };
    };
    let station = bench.steps.get(step).ok_or("No such step")?;
    let kind = kind_in(station.apparatus, carried, id)?;
    let input = Input {
        id,
        amount: 1,
        kind,
    };
    let mut after = station.clone();
    after.inputs.set(n, Some(input));
    station_ok(&after)?;
    Ok(Some(input))
}

/// Puts the carried stack `id` in a space if it fits, or empties it with
/// `None`; whether anything changed.
pub(super) fn drop_in(
    bench: &mut Bench,
    carried: &Inventory,
    place: Place,
    id: Option<Id>,
) -> bool {
    if let (Place::Ghost(step, n), Some(id)) = (place, id) {
        let before = bench.steps.clone();
        bench.drop_on_ghost(carried, (step, n), id);
        return bench.steps != before;
    }
    let input = match id {
        None => None,
        Some(id) => match fits(bench, carried, place, id) {
            Ok(Some(input)) => Some(input),
            Ok(None) => {
                bench.source = Some(id);
                bench.made = None;
                return true;
            }
            Err(_) => return false,
        },
    };
    put(bench, place, input);
    true
}

/// Puts `input` in a space as it is (or empties it).
pub(super) fn put(bench: &mut Bench, place: Place, input: Option<Input<Kind>>) {
    bench.made = None;
    match place {
        Place::Source => bench.source = input.map(|input| input.id),
        Place::Input(step, n) => {
            if let Some(station) = bench.steps.get_mut(step) {
                station.inputs.set(n, input);
            }
        }
        Place::Ghost(..) => {}
    }
}

/// What dragging box `from` onto box `to` would do: what each holds after
/// the two swap (counted as where they go), or why not.
pub(super) fn swap_fits(
    bench: &Bench,
    carried: &Inventory,
    (from, to): ((usize, usize), (usize, usize)),
) -> Result<(Input<Kind>, Option<Input<Kind>>), Refusal> {
    let station = |step: usize| bench.steps.get(step).ok_or("No such step");
    let moved = station(from.0)?.inputs.get(from.1).ok_or("Nothing there")?;
    let back = station(to.0)?.inputs.get(to.1);
    let moved = Input {
        kind: kind_in(station(to.0)?.apparatus, carried, moved.id)?,
        ..moved
    };
    let back = match back {
        Some(back) => Some(Input {
            kind: kind_in(station(from.0)?.apparatus, carried, back.id)?,
            ..back
        }),
        None => None,
    };
    let mut steps = bench.steps.clone();
    swap(&mut steps, |s| &mut s.inputs, (from, to), (moved, back));
    station_ok(&steps[from.0])?;
    station_ok(&steps[to.0])?;
    Ok((moved, back))
}

/// Swaps two boxes if they may be (`swap_fits`); whether they were.
pub(super) fn swap_boxes(
    bench: &mut Bench,
    carried: &Inventory,
    (from, to): ((usize, usize), (usize, usize)),
) -> bool {
    let Ok(contents) = swap_fits(bench, carried, (from, to)) else {
        return false;
    };
    swap(&mut bench.steps, |s| &mut s.inputs, (from, to), contents);
    bench.made = None;
    true
}

/// The faint pictures in empty spaces, saying what each is for.
#[derive(Resource)]
pub(super) struct SpaceIcons {
    source: Handle<Image>,
    herb: Handle<Image>,
    liquid: Handle<Image>,
    alcohol: Handle<Image>,
    powder: Handle<Image>,
}

impl FromWorld for SpaceIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            source: assets.load("icons/lorc/bubbling-bowl.png"),
            herb: assets.load("icons/delapouite/herbs-bundle.png"),
            liquid: assets.load("icons/delapouite/water-flask.png"),
            alcohol: assets.load("icons/delapouite/beer-bottle.png"),
            powder: assets.load("icons/lorc/powder.png"),
        }
    }
}

impl SpaceIcons {
    /// An empty space's picture: the source's, or what the apparatus
    /// mostly takes.
    pub(super) fn of(&self, place: Place, bench: &Bench) -> Handle<Image> {
        let apparatus = match place {
            Place::Source => return self.source.clone(),
            Place::Input(step, _) | Place::Ghost(step, _) => {
                bench.steps.get(step).map(|s| s.apparatus)
            }
        };
        match apparatus {
            Some(Apparatus::Retort) => self.liquid.clone(),
            Some(Apparatus::Alembic) => self.alcohol.clone(),
            Some(Apparatus::Filter) => self.powder.clone(),
            _ => self.herb.clone(),
        }
    }
}
