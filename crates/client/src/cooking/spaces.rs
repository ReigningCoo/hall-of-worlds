//! The drop spaces: where on the panel something can be put (each row's
//! source, a step's input boxes, the water faced, the culture), how many
//! are shown, and what is in each. A step's boxes (`craft_panel::Inputs`,
//! crafting panels plan PR 4) are one kind, taking any raw food or water,
//! milk or honey, with a new empty one while there is room; what each takes
//! and its limits are in `limits`. A click or tap on a filled space empties
//! it, and on the water faced adds 100 ml (going back to none past the most).

use bevy::prelude::*;

use shared::cooking::{Ingredients, PART_GRAMS, weighed_unit};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind};

use shared::pour::{BOTTLE_ML, Held};

use super::bench::{Bench, Kind, Station};
use super::limits::has_room;

pub(super) use shared::cooking::{MOST_FOODS, MOST_LIQUIDS};

/// Millilitres added a time to a liquid or the water faced.
pub(super) const ML_STEP: u32 = BOTTLE_ML;
/// The grams each one of the number on a weighed food stands for.
pub(super) const GRAMS_SHOWN: u32 = 100;
/// The most millilitres of water faced a step takes before going back to none.
pub(super) const MOST_FACED: u32 = 1000;

/// One drop space.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
    /// The row's intermediate to start from.
    Source(u8),
    /// The step's `n`th input box.
    Input(usize, usize),
    /// The step's water from the water faced.
    Faced(usize),
    /// The culture for an output that ferments.
    Culture,
    /// The step's `n`th ghost: what a recipe loaded by Make still misses
    /// there (`ghosts`).
    Ghost(usize, usize),
}

/// The spaces a step shows: its boxes (those filled and one more while
/// there is room), the water faced while there is water to face (or some is
/// in), and its `ghosts`.
pub(super) fn places(
    step: usize,
    station: &Station,
    water_faced: bool,
    ghosts: usize,
) -> Vec<Place> {
    let boxes = station.inputs.shown(has_room(station));
    let mut places: Vec<Place> = (0..boxes).map(|n| Place::Input(step, n)).collect();
    if water_faced || station.faced > 0 {
        places.push(Place::Faced(step));
    }
    places.extend((0..ghosts).map(|n| Place::Ghost(step, n)));
    places
}

/// What is in a space: a stack and how much of it (items, millilitres or
/// grams).
pub(super) fn in_place(bench: &Bench, place: Place) -> Option<(Id, u32)> {
    match place {
        Place::Source(row) => bench
            .sources
            .get(usize::from(row))
            .copied()?
            .map(|id| (id, 1)),
        Place::Input(step, n) => {
            let input = bench.steps.get(step)?.inputs.get(n)?;
            Some((input.id, input.amount))
        }
        Place::Faced(_) | Place::Ghost(..) => None,
        Place::Culture => bench.culture.map(|id| (id, 1)),
    }
}

/// The most millilitres a stack can give: whole bottles, or what a vessel
/// or cask holds.
pub(super) fn most_ml(carried: &Inventory, id: Id) -> u32 {
    let Some(stack) = carried.find(id) else {
        return 0;
    };
    match stack.top().kind {
        ItemKind::Bottle => stack.count() * BOTTLE_ML,
        _ => Held::of(stack.top()).map_or(0, |held| held.ml),
    }
}

/// How much one drop of `item` puts in: one, 100 ml, or a cut's or part's
/// usual weight.
pub(super) fn one_drop(kind: Kind, item: &Item) -> u32 {
    match kind {
        Kind::Food => 1,
        Kind::Liquid => ML_STEP,
        Kind::Weighed => (Ingredients::built_in().of_item(item))
            .and_then(|def| weighed_unit(def.source))
            .unwrap_or(PART_GRAMS),
    }
}

/// The most a stack can give: any number of items (`Bench::most_runs` and the
/// order's check count them), else what it holds or weighs.
pub(super) fn most_put(kind: Kind, carried: &Inventory, id: Id) -> u32 {
    match kind {
        Kind::Food => u32::MAX,
        Kind::Liquid => most_ml(carried, id),
        Kind::Weighed => carried.find(id).map_or(0, Item::total_weight),
    }
}

/// The number shown on a box for `amount` in it: items, or 100 ml or 100 g
/// at a time.
pub(super) fn shown_count(kind: Kind, amount: u32) -> u32 {
    match kind {
        Kind::Food => amount,
        Kind::Liquid => amount / ML_STEP,
        Kind::Weighed => amount.div_ceil(GRAMS_SHOWN),
    }
}

/// The water faced clicked or tapped: 100 ml more, none past the most.
pub(super) fn more_faced(bench: &mut Bench, step: usize) {
    bench.made = None;
    if let Some(station) = bench.steps.get_mut(step) {
        let more = station.faced + ML_STEP;
        station.faced = if more > MOST_FACED { 0 } else { more };
    }
}

/// The faint pictures in empty spaces, saying what each is for.
#[derive(Resource)]
pub(super) struct SpaceIcons {
    source: Handle<Image>,
    food: Handle<Image>,
    faced: Handle<Image>,
    culture: Handle<Image>,
    oven: Handle<Image>,
    knife: Handle<Image>,
}

impl FromWorld for SpaceIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            source: assets.load("icons/lorc/bubbling-bowl.png"),
            food: assets.load("icons/delapouite/berries-bowl.png"),
            faced: assets.load("icons/lorc/drop.png"),
            culture: assets.load("icons/delapouite/bread.png"),
            oven: assets.load("icons/delapouite/chicken-oven.png"),
            knife: assets.load("icons/lorc/bowie-knife.png"),
        }
    }
}

impl SpaceIcons {
    /// A tool's icon, for those drawn without an item (`boxes::tool_item`).
    pub(super) fn tool(&self, tool: shared::cooking::Tool) -> Handle<Image> {
        match tool {
            shared::cooking::Tool::Knife => self.knife.clone(),
            _ => self.oven.clone(),
        }
    }

    pub(super) fn of(&self, place: Place) -> Handle<Image> {
        match place {
            Place::Source(_) => self.source.clone(),
            Place::Input(..) | Place::Ghost(..) => self.food.clone(),
            Place::Faced(_) => self.faced.clone(),
            Place::Culture => self.culture.clone(),
        }
    }
}

/// What a space is for, as its tip.
pub(super) fn tip(place: Place) -> &'static str {
    match place {
        Place::Source(_) => "Dough, stock, butter or another intermediate to start the row from",
        Place::Input(..) => {
            "A raw food, or water, milk or honey (100 ml a drop), or meat (500 g a drop, other \
             parts 100 g): drop it again for more"
        }
        Place::Faced(_) => "Water from the water faced: click or tap for 100 ml more",
        Place::Culture => "A culture (yeast, yoghurt, koji) for whatever ferments",
        Place::Ghost(..) => "Missing: drop one here, or click or tap to cook without it",
    }
}
