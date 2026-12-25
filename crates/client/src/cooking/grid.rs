//! Drawing the panel into its canvases: along the top, every tool
//! (`ToolNode`, an octagon outlined red when not to hand, else in the
//! quality of the one used: the kitchen's first, else the best carried);
//! under it, the grid of places, each an empty place (`PlaceNode`) or a
//! step's tool (`StepNode`, a join stretched over both rows, outlined as its
//! tool) with its drop spaces under it (`SpaceNode`; a row's first step's start with the row's
//! source); and the culture's space. Drawn again whenever the process,
//! what is carried, the skills, the kitchen or a drag's aim changes.

use bevy::prelude::*;
use shared::alchemy::steps_allowed;
use shared::cooking::{CookingSkills, Tool};
use shared::id::Id;
use shared::item::Inventory;

use super::bench::{Bench, Kind, ROWS};
use super::boxes::{FORM, id, tool_look, top_tip};
use super::drag::{BenchAim, Dragging};
use super::ghost_space::{ghost_shown, source_missing_tip};
use super::grid_nodes::{at, place_id, row_node, spaces_node, water_shown};
use super::kitchen::{KitchenNow, Kitchens};
use super::reading::Naming;
use super::spaces::{ML_STEP, Place, SpaceIcons, in_place, places, shown_count, tip};
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::craft_panel::{space_shown, spawn_place, spawn_running, spawn_step, spawn_tool};
use crate::dom::Solid;
use crate::inventory::Carried;
use crate::widgets::{HoverTip, ToolEdge};

/// The top row's canvas.
#[derive(Component)]
pub(super) struct ToolRow;

/// The grid's canvas.
#[derive(Component)]
pub(super) struct GridCanvas;

/// The culture space's canvas.
#[derive(Component)]
pub(super) struct CultureCanvas;

/// A tool in the top row.
#[derive(Component, Clone, Copy)]
pub(super) struct ToolNode(pub(super) Tool);

/// A step's box in the grid.
#[derive(Component, Clone, Copy)]
pub(super) struct StepNode(pub(super) usize);

/// An empty place in the grid: its column and row.
#[derive(Component, Clone, Copy)]
pub(super) struct PlaceNode(pub(super) u8, pub(super) u8);

/// A drop space.
#[derive(Component, Clone, Copy)]
pub(super) struct SpaceNode(pub(super) Place);

/// A canvas just built.
type NewCanvas = Or<(Added<ToolRow>, Added<GridCanvas>, Added<CultureCanvas>)>;

/// What drawing reads.
type Reads<'w> = (
    Res<'w, Carried>,
    Res<'w, CharacterSheet>,
    Res<'w, Kitchens>,
    Res<'w, BenchAim>,
    Res<'w, SpaceIcons>,
    Res<'w, Wording>,
);

#[allow(clippy::type_complexity)]
pub(super) fn draw_grid(
    mut bench: ResMut<Bench>,
    (carried, sheet, kitchens, aim, icons, wording): Reads,
    canvases: Query<
        (Entity, Has<ToolRow>, Has<GridCanvas>),
        Or<(With<ToolRow>, With<GridCanvas>, With<CultureCanvas>)>,
    >,
    added: Query<(), NewCanvas>,
    mut commands: Commands,
) {
    let kitchen = &kitchens.0;
    if carried.is_changed() || kitchens.is_changed() {
        let there = |id: Id| carried.0.find(id).is_some() || kitchen.stored(id).is_some();
        if bench.uses().iter().any(|(id, ..)| !there(*id))
            || bench.culture.is_some_and(|id| !there(id))
        {
            bench.keep_there(there);
        }
        // What a recipe loaded by Make misses, picked up since.
        if !bench.is_running() && bench.missing_any(&carried.0) {
            bench.top_up(&carried.0, kitchen);
        }
    }
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    if !(changed || kitchens.is_changed() || aim.is_changed() || !added.is_empty()) {
        return;
    }
    let skills = CookingSkills::of(&sheet.0.skills);
    let allowed = steps_allowed(skills.cooking_percent()) as usize;
    let draw = Draw {
        bench: &bench,
        carried: &carried.0,
        kitchen,
        aim: &aim,
        icons: &icons,
        naming: (&sheet.0.fungi, &wording.0),
    };
    for (canvas, tools, grid) in &canvases {
        commands.entity(canvas).despawn_related::<Children>();
        commands.entity(canvas).with_children(|within| {
            if tools {
                draw.tools(within);
            } else if grid {
                draw.grid(within, allowed);
            } else {
                draw.space(within, Place::Culture);
            }
        });
    }
}

/// What the canvases are drawn from.
struct Draw<'a> {
    bench: &'a Bench,
    carried: &'a Inventory,
    kitchen: &'a KitchenNow,
    aim: &'a BenchAim,
    icons: &'a SpaceIcons,
    naming: Naming<'a>,
}

impl Draw<'_> {
    /// Every tool, red when neither carried nor in the kitchen.
    fn tools(&self, parent: &mut ChildSpawnerCommands) {
        parent.spawn(row_node()).with_children(|row| {
            for tool in Tool::ALL {
                let to_hand = self.carried.has_cooking_tool(tool, self.kitchen.kitchen());
                let tip = top_tip(tool, to_hand, self.naming.1);
                let marks = (ToolNode(tool), id("tool", tool.index()));
                let edge = ToolEdge::of(self.kitchen.used_quality(tool, self.carried));
                spawn_tool(row, tool_look(tool, edge, tip, self.icons), false, marks);
            }
        });
    }

    /// The grid: the places of each row.
    fn grid(&self, parent: &mut ChildSpawnerCommands, allowed: usize) {
        let columns = self.bench.columns_shown();
        let node = Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::auto(u16::from(columns)),
            grid_template_rows: RepeatedGridTrack::auto(ROWS as u16),
            column_gap: px(8),
            row_gap: px(8),
            justify_content: JustifyContent::Start,
            justify_items: JustifyItems::Start,
            ..default()
        };
        // Steps past the allowed, in the order they run.
        let order = self.bench.in_order();
        parent.spawn(node).with_children(|grid| {
            for row in 0..ROWS as u8 {
                for column in 0..columns {
                    match self.bench.step_at(column, row) {
                        Some(step) if self.bench.steps[step].row == row => {
                            let over =
                                order.iter().position(|&s| s == step).unwrap_or(0) >= allowed;
                            self.step(grid, step, over);
                        }
                        Some(_) => {}
                        None => {
                            let aimed =
                                self.aim.place.filter(|p| p.0 == (column, row)).map(|p| p.1);
                            grid.spawn(at(column, row, 1)).with_children(|cell| {
                                let marks = (
                                    PlaceNode(column, row),
                                    id("place", usize::from(column) * 10 + usize::from(row)),
                                );
                                spawn_place(cell, (aimed, "Drop a tool here"), marks);
                            });
                        }
                    }
                }
            }
        });
    }

    /// A step's box and spaces, in its place.
    fn step(&self, grid: &mut ChildSpawnerCommands, step: usize, over: bool) {
        let station = &self.bench.steps[step];
        let dragged = self.aim.dragging == Some(Dragging::Step(step));
        let join = station.height > 1;
        let name = station.tool.name();
        let tip = match (over, join) {
            (true, _) => format!("{name}: past the steps allowed, halving the chance"),
            (false, true) => format!("{name}, joining both rows: click or tap to split"),
            (false, false) => format!("{name}: click or tap to join both rows"),
        };
        let tip = match self.kitchen.used_quality(station.tool, self.carried) {
            None => format!("{tip} (not to hand)"),
            Some(_) => tip,
        };
        let column = at(station.column, station.row, station.height);
        grid.spawn(column).with_children(|column| {
            let marks = (StepNode(step), id("step", step));
            let edge = match over {
                true => ToolEdge::MISSING,
                false => ToolEdge::of(self.kitchen.used_quality(station.tool, self.carried)),
            };
            let mut look = tool_look(station.tool, edge, tip, self.icons);
            if dragged {
                (look.item, look.icon) = (None, Handle::default());
            }
            spawn_step(column, (look, station.height), false, marks, |inside| {
                spawn_running(inside, FORM, step)
            });
            column.spawn(spaces_node()).with_children(|spaces| {
                // The intermediate a row starts from goes in with its first
                // step's (a join's, both rows').
                for row in 0..ROWS as u8 {
                    if self.bench.first_in_row(row) == Some(step) {
                        self.space(spaces, Place::Source(row));
                    }
                }
                let ghosts = station.ghosts(self.carried).len();
                for place in places(step, station, self.kitchen.water_faced, ghosts) {
                    self.space(spaces, place);
                }
            });
        });
    }

    /// One drop space.
    fn space(&self, parent: &mut ChildSpawnerCommands, place: Place) {
        let faced = match place {
            Place::Faced(step) => self.bench.steps.get(step).map_or(0, |s| s.faced),
            _ => 0,
        };
        let water = (faced > 0).then(water_shown);
        let input = match place {
            Place::Input(step, n) => self.bench.steps.get(step).and_then(|s| s.inputs.get(n)),
            _ => None,
        };
        let kind = input.map_or(Kind::Food, |input| input.kind);
        let stack = in_place(self.bench, place).and_then(|(id, n)| {
            let item = self.carried.find(id).or_else(|| self.kitchen.stored(id))?;
            Some((item, shown_count(kind, n)))
        });
        let stack = stack.or(water.as_ref().map(|item| (item, faced / ML_STEP)));
        let aimed = self
            .aim
            .space
            .filter(|(on, _)| *on == place)
            .map(|(_, ok)| ok);
        let filled = stack.is_some();
        let mut shown = space_shown(stack, self.icons.of(place), aimed.map(|ok| ok.is_ok()));
        let mut words = match input {
            Some(input) if kind == Kind::Weighed => format!("{} g. {}", input.amount, tip(place)),
            _ => tip(place).to_owned(),
        };
        if let (Place::Input(..), true) = (place, filled) {
            words.push_str(". Click or tap to take it out, or drag it to another box");
        }
        let aimed = aimed.map(|ok| ok.is_ok());
        if let Place::Ghost(step, n) = place
            && let Some(ghost) = ghost_shown(
                (self.bench, self.carried),
                (step, n),
                aimed,
                (self.icons, self.naming),
            )
        {
            (shown, words) = ghost;
        }
        if let Place::Source(row) = place
            && let Some(missing) = source_missing_tip(self.bench, row)
        {
            shown.aim = aimed.or(Some(false));
            words = missing;
        }
        if let Some((on, Err(why))) = self.aim.space
            && on == place
        {
            words = why.to_owned();
        }
        let (name, at) = place_id(place);
        parent.spawn((
            shown,
            SpaceNode(place),
            HoverTip(words),
            Solid,
            id(name, at),
        ));
    }
}
