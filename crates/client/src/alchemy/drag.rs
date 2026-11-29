//! Building the process by mouse or finger: an apparatus dragged down from the
//! top row goes in as a step where it is let go (between two, or at the end),
//! or at the end on a click or tap; a step dragged along the row moves there,
//! and dragged off the row is taken out. An item dragged from a grid onto a
//! drop space goes in if it may, replacing what is there (the item itself
//! goes back where it was, as on the action bar); a filled box dragged onto
//! another swaps with it, and dragged anywhere else is emptied; a click or
//! tap on a filled space empties it, and on a ghost gives up on it. Nothing
//! changes while it runs. An apparatus not known yet is neither clicked nor
//! dragged.
//!
//! What is dragged is `dom`'s (`HeldObject`), drawn as a kind of item is on
//! the action bar: `press_bench` picks up before it, `drop_on_bench` says what
//! a drop would do, and does it, after.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::ability::Ability;
use shared::alchemy::Apparatus;

use super::bench::Bench;
use super::rows::{ApparatusNode, EndNode, ProcessRow, SpaceNode, StepNode};
use super::spaces::{Place, drop_in, fits, in_place, put, swap_boxes, swap_fits};
use crate::common::{HeldRefusal, TouchGesture, UiPointer};
use crate::craft_panel::{Press, Presser, Refusal, pick_up_input, pick_up_tool};
use crate::dom::{Dropped, Finder, HeldObject};
use crate::inventory::Carried;
use crate::widgets::logical_rect;

/// What of the panel is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dragging {
    /// An apparatus from the top row.
    New(Apparatus),
    /// The step at this place.
    Step(usize),
    /// A step's filled input box: the step and its place there.
    Input(usize, usize),
}

/// What is at a point of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Apparatus(Apparatus),
    Step(usize),
    Space(Place),
}

/// A mouse press on the panel that may become a drag.
#[derive(Resource, Default)]
pub(super) struct BenchDrag(Presser<Spot>);

/// What a drag would do, for the rows to show: what is dragged, the place in
/// the row it would go, and the drop space an item is over with whether it
/// may go there (or why not).
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(super) struct BenchAim {
    pub(super) dragging: Option<Dragging>,
    pub(super) insert: Option<usize>,
    pub(super) space: Option<(Place, Result<(), Refusal>)>,
}

/// Finds what of the panel is at a point, or a node is in.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct BenchSpots<'w, 's> {
    finder: Finder<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    kit: Query<'w, 's, &'static ApparatusNode>,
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
                // Locked: not known yet.
                (!node.1).then_some(Spot::Apparatus(node.0))
            } else if let Ok(node) = self.steps.get(entity) {
                Some(Spot::Step(node.0))
            } else {
                self.spaces.get(entity).ok().map(|node| Spot::Space(node.0))
            }
        })
    }
}

/// Presses on the panel, before widgets see them: clicks and taps add a step
/// or empty a space; dragging an apparatus, a step or a filled box picks it
/// up.
#[allow(clippy::too_many_arguments)]
pub(super) fn press_bench(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (pointer, gesture, ui_scale): (Res<UiPointer>, Res<TouchGesture>, Res<UiScale>),
    spots: BenchSpots,
    carried: Res<Carried>,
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
    let act = |press: Press<Spot>| match press {
        Press::PickUp(Spot::Space(Place::Input(step, n)), by) => {
            let Some(item) =
                (in_place(&bench, Place::Input(step, n))).and_then(|id| carried.0.find(id))
            else {
                return false;
            };
            pick_up_input(&mut object, item, Ability::Alchemy, by);
            aim.dragging = Some(Dragging::Input(step, n));
            true
        }
        Press::PickUp(spot, by) => {
            let (dragging, apparatus) = match spot {
                Spot::Apparatus(apparatus) => (Dragging::New(apparatus), apparatus),
                Spot::Step(at) => (Dragging::Step(at), bench.steps[at].apparatus),
                Spot::Space(_) => return false,
            };
            let Some(kind) = apparatus.item() else {
                return false;
            };
            let tool = (apparatus.name(), Some(kind), Handle::default());
            pick_up_tool(&mut object, tool, Ability::Alchemy, by);
            aim.dragging = Some(dragging);
            true
        }
        Press::Click(Spot::Apparatus(apparatus)) => {
            let end = bench.steps.len();
            bench.insert(end, apparatus);
            false
        }
        Press::Click(Spot::Space(Place::Ghost(step, n))) => {
            bench.give_up(&carried.0, (step, n));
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
    carried: Res<Carried>,
    mut bench: ResMut<Bench>,
    mut aim: ResMut<BenchAim>,
    mut refusal: ResMut<HeldRefusal>,
) {
    let mut now = BenchAim {
        dragging: aim.dragging,
        ..default()
    };
    let running = bench.is_running();
    if let Some(held) = object.thing() {
        if held.ability().is_some()
            && matches!(aim.dragging, Some(Dragging::New(_) | Dragging::Step(_)))
        {
            now.insert = object.at.and_then(|at| places.insert_at(at));
        }
        let over = object.over.front.and_then(|f| spots.of(f));
        if let Some(Spot::Space(place)) = over {
            let ok = match (held.item(), aim.dragging) {
                _ if running => Err("Not while it runs"),
                (Some(item), _) => fits(&bench, &carried.0, place, item.id).map(|_| ()),
                (None, Some(Dragging::Input(step, n))) => match place {
                    Place::Input(to_step, to) => {
                        swap_fits(&bench, &carried.0, ((step, n), (to_step, to))).map(|_| ())
                    }
                    Place::Source => Err("Only a Paste, Ointment or Powder to start from"),
                    Place::Ghost(..) => Err("Drop it on an empty box"),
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
            drop_in(&mut bench, &carried.0, place, Some(item.id));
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
                    swap_boxes(&mut bench, &carried.0, ((step, n), (to_step, to)));
                }
                // Back on itself, or refused: nothing changes.
                Some(Spot::Space(_)) => {}
                _ => put(&mut bench, Place::Input(step, n), None),
            }
            continue;
        }
        let insert = drop.at.and_then(|at| places.insert_at(at));
        match (dragging, insert) {
            (Dragging::New(apparatus), Some(at)) => bench.insert(at, apparatus),
            (Dragging::Step(from), Some(to)) => bench.shift(from, to),
            (Dragging::Step(from), None) => bench.remove(from),
            _ => {}
        }
        now.insert = None;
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

/// Where the process row and its steps are.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Places<'w, 's> {
    row: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<ProcessRow>>,
    steps: Query<
        'w,
        's,
        (
            &'static StepNode,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    end: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<EndNode>>,
}

impl Places<'_, '_> {
    /// The place in the row a step let go at `at` (interface pixels) goes:
    /// before the first step whose middle is right of it; none off the row.
    fn insert_at(&self, at: Vec2) -> Option<usize> {
        let (node, transform) = self.row.iter().next()?;
        let (corner, size) = logical_rect(node, transform);
        let (end_corner, end_size) = (self.end.iter().next())
            .map_or((corner, size), |(node, transform)| {
                logical_rect(node, transform)
            });
        // The row's height is its boxes'; its width runs to the end box.
        let right = (end_corner.x + end_size.x).max(corner.x + size.x);
        let inside = at.x >= corner.x - 8.0
            && at.x <= right + 8.0
            && at.y >= corner.y - 8.0
            && at.y <= corner.y + size.y + 8.0;
        if !inside {
            return None;
        }
        let before = self.steps.iter().filter(|(_, node, transform)| {
            let (corner, size) = logical_rect(node, transform);
            corner.x + size.x / 2.0 < at.x
        });
        Some(before.count())
    }
}
