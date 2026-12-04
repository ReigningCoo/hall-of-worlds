//! Building the rows by mouse or finger, as on the Cooking panel: a tool
//! dragged down from the top goes in as a step where it is let go (in the
//! top or bottom row, between two or at the end), or at the end of the top
//! row on a click or tap; a step dragged along or between the rows moves
//! there, and dragged off them is taken out; a click or tap on a Blowpipe
//! or Pliers step makes it the join over both rows, or the join a step
//! again. An item dragged from the Inventory (or a Lapidary Wheel's
//! storage) onto a box goes in if it may, replacing what is there; a filled
//! box dragged onto another swaps with it, and dragged anywhere else is
//! emptied; a click or tap on a filled box empties it, on the design takes
//! it off. Nothing changes while it runs, and a locked tool is neither
//! clicked nor dragged.
//!
//! What is dragged is `dom`'s (`HeldObject`): `press_bench` picks up before
//! it, `drop_on_bench` says what a drop would do, and does it, after.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::jewellery::{Row, Tool};

use super::bench::Bench;
use super::here::Shop;
use super::limits::to_hand;
use super::places::Places;
use super::rows::{SpaceNode, StepNode, ToolNode};
use super::spaces::{Place, SpaceIcons, drop_in, fits, in_place, put, swap_boxes, swap_fits};
use crate::common::{HeldRefusal, TouchGesture, UiPointer};
use crate::craft_panel::{Press, Presser, Refusal, pick_up_input, pick_up_tool};
use crate::dom::{Dropped, Finder, HeldObject};
use crate::inventory::Carried;

/// What of the panel is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dragging {
    /// A tool from the top.
    New(Tool),
    /// The step at this place.
    Step(usize),
    /// A step's filled box: the step and its place there.
    Input(usize, usize),
}

/// What is at a point of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tool(Tool),
    Step(usize),
    Space(Place),
}

/// A mouse press on the panel that may become a drag.
#[derive(Resource, Default)]
pub(super) struct BenchDrag(Presser<Spot>);

/// What a drag would do, for the rows to show: what is dragged, the row's
/// end place a step would go to, and the box an item is over with whether
/// it may go there (or why not).
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(super) struct BenchAim {
    pub(super) dragging: Option<Dragging>,
    pub(super) end: Option<Row>,
    pub(super) space: Option<(Place, Result<(), Refusal>)>,
}

/// Finds what of the panel is at a point, or a node is in.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct BenchSpots<'w, 's> {
    finder: Finder<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    kit: Query<'w, 's, &'static ToolNode>,
    steps: Query<'w, 's, &'static StepNode>,
    spaces: Query<'w, 's, &'static SpaceNode>,
}

impl BenchSpots<'_, '_> {
    fn at(&self, at: Vec2) -> Option<Spot> {
        self.of(self.finder.target_at(at)?)
    }

    fn of(&self, front: Entity) -> Option<Spot> {
        let up = std::iter::once(front).chain(self.parents.iter_ancestors(front));
        up.into_iter().find_map(|entity| {
            if let Ok(node) = self.kit.get(entity) {
                // Locked: its sub-skill not known yet.
                (!node.1).then_some(Spot::Tool(node.0))
            } else if let Ok(node) = self.steps.get(entity) {
                Some(Spot::Step(node.0))
            } else {
                self.spaces.get(entity).ok().map(|node| Spot::Space(node.0))
            }
        })
    }
}

/// Presses on the panel, before widgets see them: clicks and taps add a
/// step, join or split one, or empty a box; dragging a tool, a step or a
/// filled box picks it up.
#[allow(clippy::too_many_arguments)]
pub(super) fn press_bench(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (pointer, gesture, ui_scale): (Res<UiPointer>, Res<TouchGesture>, Res<UiScale>),
    spots: BenchSpots,
    (carried, shop, icons): (Res<Carried>, Res<Shop>, Res<SpaceIcons>),
    mut bench: ResMut<Bench>,
    (mut drag, mut aim, mut object): (ResMut<BenchDrag>, ResMut<BenchAim>, ResMut<HeldObject>),
) {
    if !bench.is_open() {
        drag.0.forget();
        return;
    }
    let free = object.thing().is_none();
    let locked = bench.is_running();
    let pointing = (&*pointer, &*gesture, &*ui_scale);
    let storage = &shop.0.storage;
    let act = |press: Press<Spot>| match press {
        Press::PickUp(Spot::Space(Place::Input(step, n)), by) => {
            let item = (in_place(&bench, Place::Input(step, n)))
                .and_then(|input| to_hand(&carried.0, storage, input.id));
            let Some(item) = item else {
                return false;
            };
            pick_up_input(&mut object, item, Ability::Jewellery, by);
            aim.dragging = Some(Dragging::Input(step, n));
            true
        }
        Press::PickUp(spot, by) => {
            let (dragging, tool) = match spot {
                Spot::Tool(tool) => (Dragging::New(tool), tool),
                Spot::Step(at) => (Dragging::Step(at), bench.steps[at].tool),
                Spot::Space(_) => return false,
            };
            // Held as drawn: an icon, or its item.
            let icon = icons.of(tool).clone();
            let item = tool.item().filter(|_| icon == Handle::default());
            let held = (tool.name(), item, icon);
            pick_up_tool(&mut object, held, Ability::Jewellery, by);
            aim.dragging = Some(dragging);
            true
        }
        Press::Click(Spot::Tool(tool)) => {
            bench.push(tool);
            false
        }
        Press::Click(Spot::Step(at)) => {
            bench.toggle_join(at);
            false
        }
        Press::Click(Spot::Space(Place::Draft)) if bench.draft.is_some() => {
            put(&mut bench, Place::Draft, None);
            false
        }
        Press::Click(Spot::Space(place)) if in_place(&bench, place).is_some() => {
            put(&mut bench, place, None);
            false
        }
        Press::Click(_) => false,
    };
    let at = |at: Vec2| spots.at(at);
    drag.0.read(&mut mouse, pointing, at, (free, locked), act);
}

/// Where a drag would go, and making the change when it is let go.
#[allow(clippy::too_many_arguments)]
pub(super) fn drop_on_bench(
    object: Res<HeldObject>,
    mut dropped: MessageReader<Dropped>,
    spots: BenchSpots,
    places: Places,
    (carried, shop): (Res<Carried>, Res<Shop>),
    mut bench: ResMut<Bench>,
    mut aim: ResMut<BenchAim>,
    mut refusal: ResMut<HeldRefusal>,
) {
    let sources = (&carried.0, &shop.0.storage[..]);
    let mut now = BenchAim {
        dragging: aim.dragging,
        ..default()
    };
    let running = bench.is_running();
    let moving = |dragging: Option<Dragging>| match dragging {
        Some(Dragging::Step(at)) => Some(at),
        _ => None,
    };
    if let Some(held) = object.thing() {
        if held.ability().is_some()
            && matches!(aim.dragging, Some(Dragging::New(_) | Dragging::Step(_)))
        {
            let to = object
                .at
                .and_then(|at| places.insert_at(at, moving(aim.dragging)));
            now.end = to.and_then(|(row, n)| {
                let except = usize::from(moving(aim.dragging).is_some_and(|at| {
                    bench
                        .steps
                        .get(at)
                        .is_some_and(|s| s.row == row || s.row == Row::Join)
                }));
                (n + except >= bench.drawn_in(row)).then_some(row)
            });
        }
        let over = object.over.front.and_then(|f| spots.of(f));
        if let Some(Spot::Space(place)) = over {
            let ok = match (held.item(), aim.dragging) {
                _ if running => Err("Not while it runs"),
                (Some(item), _) => fits(&bench, sources, place, item.id).map(|_| ()),
                (None, Some(Dragging::Input(step, n))) => match place {
                    Place::Input(to_step, to) => {
                        swap_fits(&bench, ((step, n), (to_step, to))).map(|_| ())
                    }
                    Place::Draft => Err("Only a design, by Use on the Designs tab"),
                },
                _ => Ok(()),
            };
            if held.item().is_some() || matches!(aim.dragging, Some(Dragging::Input(..))) {
                now.space = Some((place, ok));
            }
        }
    }
    for drop in dropped.read() {
        let over = drop.over.front.and_then(|front| spots.of(front));
        if let Some(item) = drop.thing.item()
            && let Some(Spot::Space(place)) = over
            && !running
        {
            drop_in(&mut bench, sources, place, item.id);
        }
        if drop.thing.ability().is_none() {
            continue;
        }
        let Some(dragging) = now.dragging.take() else {
            continue;
        };
        if let Dragging::Input(step, n) = dragging {
            match over {
                Some(Spot::Space(Place::Input(to_step, to))) => {
                    swap_boxes(&mut bench, ((step, n), (to_step, to)));
                }
                // Back on itself, or refused: nothing changes.
                Some(Spot::Space(_)) => {}
                _ => put(&mut bench, Place::Input(step, n), None),
            }
            continue;
        }
        let to = drop
            .at
            .and_then(|at| places.insert_at(at, moving(Some(dragging))));
        match (dragging, to) {
            (Dragging::New(tool), Some(at)) => {
                bench.insert(at, tool);
            }
            (Dragging::Step(from), Some(to)) => {
                bench.shift(from, to);
            }
            (Dragging::Step(from), None) => bench.remove(from),
            _ => {}
        }
        now.end = None;
    }
    if object.thing().is_none() {
        // Let go, or put back with Esc.
        now = BenchAim::default();
    }
    // Said in the held item's name tip, which hides the box's own.
    if let (Some((_, Err(why))), Some(_)) = (now.space, object.thing().and_then(|h| h.item())) {
        refusal.0 = Some(why);
    }
    aim.set_if_neq(now);
}
