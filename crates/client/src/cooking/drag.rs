//! Building the process by mouse or finger: a tool dragged down from the top
//! row goes in as a step on the empty place it is let go on, or at the end of
//! the top row on a click or tap; a step dragged to an empty place moves
//! there, and dragged off the grid is taken out; a click or tap on a step
//! joins both rows (or splits a join). An item dragged from a grid onto a
//! drop space goes in if it may (the item itself goes back where it was, as
//! on the action bar); a click or tap on a filled space empties it, and on
//! the water faced adds 100 ml. Nothing changes while it runs.
//!
//! What is dragged is `dom`'s (`HeldObject`), drawn as a kind of item is on
//! the action bar: `press_bench` picks up before it, `drop_on_bench` says what
//! a drop would do, and does it, after.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::ability::Ability;
use shared::cooking::Tool;
use shared::id::Id;
use shared::item::Inventory;

use super::bench::Bench;
use super::boxes::tool_item;
use super::grid::{GridCanvas, PlaceNode, SpaceNode, StepNode, ToolNode};
use super::kitchen::{KitchenNow, Kitchens};
use super::spaces::{Place, SpaceIcons, in_place, more_faced, put, takes};
use crate::common::{TouchGesture, UiPointer};
use crate::craft_panel::{Press, Presser, pick_up_tool};
use crate::dom::{Dropped, Finder, HeldObject};
use crate::inventory::Carried;
use crate::widgets::logical_rect;

/// What of the panel is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Dragging {
    /// A tool from the top row.
    New(Tool),
    /// The step at this index.
    Step(usize),
}

/// What is at a point of the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tool(Tool),
    Step(usize),
    Place(u8, u8),
    Space(Place),
}

/// A mouse press on the panel that may become a drag.
#[derive(Resource, Default)]
pub(super) struct BenchDrag(Presser<Spot>);

/// What a drag would do, for the grid to show: what is dragged, the empty
/// place it is over with whether it may go there, and the drop space an item
/// is over with whether it may go there.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(super) struct BenchAim {
    pub(super) dragging: Option<Dragging>,
    pub(super) place: Option<((u8, u8), bool)>,
    pub(super) space: Option<(Place, bool)>,
}

/// Finds what of the panel is at a point, or a node is in.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct BenchSpots<'w, 's> {
    finder: Finder<'w, 's>,
    parents: Query<'w, 's, &'static ChildOf>,
    tools: Query<'w, 's, &'static ToolNode>,
    steps: Query<'w, 's, &'static StepNode>,
    places: Query<'w, 's, &'static PlaceNode>,
    spaces: Query<'w, 's, &'static SpaceNode>,
}

impl BenchSpots<'_, '_> {
    fn at(&self, at: Vec2) -> Option<Spot> {
        self.of(self.finder.target_at(at)?)
    }

    fn of(&self, front: Entity) -> Option<Spot> {
        let up = std::iter::once(front).chain(self.parents.iter_ancestors(front));
        up.into_iter().find_map(|entity| {
            if let Ok(node) = self.tools.get(entity) {
                Some(Spot::Tool(node.0))
            } else if let Ok(node) = self.steps.get(entity) {
                Some(Spot::Step(node.0))
            } else if let Ok(node) = self.places.get(entity) {
                Some(Spot::Place(node.0, node.1))
            } else {
                self.spaces.get(entity).ok().map(|node| Spot::Space(node.0))
            }
        })
    }
}

/// Presses on the panel, before widgets see them: clicks and taps add a
/// step, join or split one, empty a space or add water faced; dragging a
/// tool or a step picks it up.
#[allow(clippy::too_many_arguments)]
pub(super) fn press_bench(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (pointer, gesture, ui_scale): (Res<UiPointer>, Res<TouchGesture>, Res<UiScale>),
    spots: BenchSpots,
    (icons, carried): (Res<SpaceIcons>, Res<Carried>),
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
    let act = |press: Press<Spot>| {
        match press {
            Press::PickUp(spot, by) => {
                let (dragging, tool) = match spot {
                    Spot::Tool(tool) => (Dragging::New(tool), tool),
                    Spot::Step(at) => (Dragging::Step(at), bench.steps[at].tool),
                    Spot::Place(..) | Spot::Space(_) => return false,
                };
                let held = (tool.name(), tool_item(tool), icons.tool(tool));
                pick_up_tool(&mut object, held, Ability::Cook, by);
                aim.dragging = Some(dragging);
                return true;
            }
            Press::Click(Spot::Tool(tool)) => {
                bench.add(tool);
            }
            Press::Click(Spot::Step(at)) => {
                bench.toggle_join(at);
            }
            Press::Click(Spot::Space(Place::Faced(step))) => more_faced(&mut bench, step),
            Press::Click(Spot::Space(Place::Ghost(step, n))) => {
                bench.give_up(&carried.0, (step, n));
            }
            Press::Click(Spot::Space(place)) if in_place(&bench, place).is_some() => {
                put(&mut bench, &carried.0, place, None);
            }
            Press::Click(_) => {}
        }
        false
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
    grid: Query<(&ComputedNode, &UiGlobalTransform), With<GridCanvas>>,
    (carried, kitchens): (Res<Carried>, Res<Kitchens>),
    mut bench: ResMut<Bench>,
    mut aim: ResMut<BenchAim>,
) {
    let mut now = BenchAim {
        dragging: aim.dragging,
        ..default()
    };
    let height = |bench: &Bench, dragging: Dragging| match dragging {
        Dragging::New(_) => (1, None),
        Dragging::Step(at) => (bench.steps.get(at).map_or(1, |s| s.height), Some(at)),
    };
    if let Some(held) = object.thing() {
        let over = object.over.front.and_then(|f| spots.of(f));
        if held.ability().is_some()
            && let Some(dragging) = aim.dragging
            && let Some(Spot::Place(column, row)) = over
        {
            let (tall, except) = height(&bench, dragging);
            let row = if tall > 1 { 0 } else { row };
            let ok = bench.free(column, row, tall, except);
            now.place = Some(((column, row), ok));
        }
        if let Some(item) = held.item()
            && let Some(Spot::Space(place)) = over
        {
            let ok = !bench.is_running() && fits(&bench, (&carried.0, &kitchens.0), place, item.id);
            now.space = Some((place, ok));
        }
    }
    for drop in dropped.read() {
        let over = drop.over.front.and_then(|front| spots.of(front));
        if let Some(item) = drop.thing.item()
            && let Some(Spot::Space(place)) = over
            && !bench.is_running()
            && fits(&bench, (&carried.0, &kitchens.0), place, item.id)
        {
            match place {
                Place::Ghost(step, n) => {
                    bench.drop_on_ghost(&carried.0, &kitchens.0, (step, n), item.id);
                }
                _ => put(&mut bench, &carried.0, place, Some(item.id)),
            }
        }
        if drop.thing.ability().is_none() {
            continue;
        }
        let Some(dragging) = now.dragging.take() else {
            continue;
        };
        let on_grid = drop.at.is_some_and(|at| {
            grid.iter().any(|(node, transform)| {
                let (corner, size) = logical_rect(node, transform);
                let inside =
                    |v: f32, from: f32, length: f32| v >= from - 8.0 && v <= from + length + 8.0;
                inside(at.x, corner.x, size.x) && inside(at.y, corner.y, size.y)
            })
        });
        match (dragging, over) {
            (Dragging::New(tool), Some(Spot::Place(column, row))) => {
                bench.place(tool, column, row);
            }
            (Dragging::Step(from), Some(Spot::Place(column, row))) => {
                bench.move_to(from, column, row);
            }
            (Dragging::Step(from), _) if !on_grid => bench.remove(from),
            _ => {}
        }
        now.place = None;
    }
    if object.thing().is_none() {
        // Let go, or put back with Esc.
        now = BenchAim::default();
    }
    aim.set_if_neq(now);
}

/// Whether the stack `id` may be dropped on this space: a ghost asks the
/// bench what it misses (`Bench::ghost_takes`), the rest `takes`.
fn fits(
    bench: &Bench,
    (carried, kitchen): (&Inventory, &KitchenNow),
    place: Place,
    id: Id,
) -> bool {
    match place {
        Place::Ghost(step, n) => bench.ghost_takes(carried, (step, n), id),
        _ => takes(carried, kitchen, place, id),
    }
}
