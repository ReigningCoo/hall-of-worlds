//! Drawing the panel into its canvases: along the top, the eight tools
//! (`ToolNode`), those whose sub-skills aren't known yet pale and locked;
//! under it, the two rows as a grid: each step (`StepNode`, a join
//! stretched over both rows) with its boxes under it (`SpaceNode`; the
//! first step's start with the design's), and an empty place at the end of
//! each row (`EndNode`) for a new step, the top row's showing what the last
//! run made. Steps are outlined red when their tools aren't to hand, else
//! in the quality of the one used (a bench's own first). Drawn again
//! whenever the steps, what is carried, the skills, the workshop or a
//! drag's aim changes.

use bevy::prelude::*;
use shared::id::Id;
use shared::jewellery::{JOINING_TOOLS, Row, Tool};

use super::bench::{Bench, Kind};
use super::drag::{BenchAim, Dragging};
use super::here::Shop;
use super::limits::{kind_of, tip, to_hand};
use super::spaces::{Place, SpaceIcons, in_place, places};
use super::tools::{
    COLUMN, FORM, does_id, id, locked_look, locked_why, step_look, step_name, used_quality,
};
use super::words::needs_words;
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::craft_panel::{
    Octagon, TOOL, draft_item, draft_shown, space_shown, spawn_picture, spawn_place, spawn_running,
    spawn_step, spawn_tool, tool_tip,
};
use crate::dom::Solid;
use crate::inventory::Carried;
use crate::widgets::{GRID_COLOUR, GRID_LINE, HoverTip, ToolEdge};

/// The top row's canvas.
#[derive(Component)]
pub(super) struct ToolRow;

/// The steps' canvas.
#[derive(Component)]
pub(super) struct StepRow;

/// A tool in the top row, and whether it is locked (neither clicked nor
/// dragged).
#[derive(Component, Clone, Copy)]
pub(super) struct ToolNode(pub(super) Tool, pub(super) bool);

/// A step's tool, and the rows it is drawn in.
#[derive(Component, Clone, Copy)]
pub(super) struct StepNode(pub(super) usize, pub(super) Row);

/// The empty place at the end of a row.
#[derive(Component, Clone, Copy)]
pub(super) struct EndNode(pub(super) Row);

/// A drop space.
#[derive(Component, Clone, Copy)]
pub(super) struct SpaceNode(pub(super) Place);

/// A canvas just built.
type NewRow = Or<(Added<ToolRow>, Added<StepRow>)>;

/// What the rows are drawn from.
type Drawing<'a> = (
    &'a Bench,
    &'a Carried,
    &'a Shop,
    &'a BenchAim,
    &'a SpaceIcons,
);

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rows(
    mut bench: ResMut<Bench>,
    (carried, sheet, shop): (Res<Carried>, Res<CharacterSheet>, Res<Shop>),
    (aim, icons, wording): (Res<BenchAim>, Res<SpaceIcons>, Res<Wording>),
    top: Query<Entity, With<ToolRow>>,
    steps: Query<Entity, With<StepRow>>,
    added: Query<(), NewRow>,
    mut commands: Commands,
) {
    if carried.is_changed() || shop.is_changed() {
        let storage = &shop.0.storage;
        let still = |id: Id, kind: Kind| kind_of(&carried.0, storage, id) == Ok(kind);
        let gone = (bench.steps.iter()).any(|s| s.inputs.0.iter().any(|i| !still(i.id, i.kind)));
        if gone {
            bench.keep_to_hand(still);
        }
    }
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    if !(changed || shop.is_changed() || aim.is_changed() || !added.is_empty()) {
        return;
    }
    for row in &top {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            row.spawn(row_node()).with_children(|row| {
                for tool in Tool::ALL {
                    let locked = locked_why(tool, &sheet.0.skills, &shop.0);
                    let marks = (ToolNode(tool, locked.is_some()), id("kit", tool.index()));
                    if let Some(why) = locked {
                        let look = locked_look(tool, icons.of(tool), &why, &wording.0);
                        spawn_tool(row, look, false, marks);
                        continue;
                    }
                    let quality = used_quality(tool, &carried.0, &shop.0);
                    let name = step_name(tool, quality);
                    let tip = tool_tip(&name, does_id(tool), &wording.0);
                    let look = step_look(tool, icons.of(tool), ToolEdge::of(quality), tip);
                    spawn_tool(row, look, false, marks);
                }
            });
        });
    }
    for row in &steps {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            draw_grid(row, (&bench, &carried, &shop, &aim, &icons));
        });
    }
}

/// The two rows: the steps with their boxes (the design's first), and an
/// empty place at the end of each row.
fn draw_grid(parent: &mut ChildSpawnerCommands, drawing: Drawing) {
    let (bench, _, _, aim, _) = drawing;
    let layout = bench.layout();
    let node = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::auto(u16::from(layout.columns)),
        grid_template_rows: RepeatedGridTrack::auto(2),
        column_gap: px(8),
        row_gap: px(8),
        justify_items: JustifyItems::Start,
        ..default()
    };
    parent.spawn(node).with_children(|grid| {
        for (at, cell) in layout.cells.iter().enumerate() {
            grid.spawn(cell_node(cell.column, cell.row, cell.height))
                .with_children(|column| draw_step(column, at, drawing));
        }
        let ends = [
            (Row::Top, layout.top_end, 0),
            (Row::Bottom, layout.bottom_end, 1),
        ];
        for (row, column, line) in ends {
            let aimed = aim.end == Some(row);
            grid.spawn(cell_node(column, line, 1))
                .with_children(|cell| {
                    end_place(cell, row, aimed, bench);
                });
        }
    });
}

/// One step: its tool, with its boxes under it.
fn draw_step(column: &mut ChildSpawnerCommands, at: usize, drawing: Drawing) {
    let (bench, carried, shop, aim, icons) = drawing;
    let station = &bench.steps[at];
    let dragged = aim.dragging == Some(Dragging::Step(at));
    let quality = used_quality(station.tool, &carried.0, &shop.0);
    let joined = bench.steps.iter().any(|s| s.row == Row::Join);
    let name = step_name(station.tool, quality);
    let tip = match station.row {
        Row::Join => format!("{name}, joining both rows: click or tap to split"),
        _ if JOINING_TOOLS.contains(&station.tool) && !joined => {
            format!("{name}: click or tap to join both rows")
        }
        _ => name,
    };
    let height = if station.row == Row::Join { 2 } else { 1 };
    let marks = (StepNode(at, station.row), id("step", at));
    let mut look = step_look(
        station.tool,
        icons.of(station.tool),
        ToolEdge::of(quality),
        tip,
    );
    if dragged {
        look.icon = Handle::default();
        look.item = None;
    }
    spawn_step(column, (look, height), false, marks, |inside| {
        spawn_running(inside, FORM, at)
    });
    column.spawn(spaces_node()).with_children(|spaces| {
        if at == 0 {
            space(spaces, Place::Draft, drawing);
        }
        for place in places(bench, at) {
            space(spaces, place, drawing);
        }
    });
}

/// One drop space.
fn space(row: &mut ChildSpawnerCommands, place: Place, drawing: Drawing) {
    let (bench, carried, shop, aim, icons) = drawing;
    let aimed = aim.space.filter(|(on, _)| *on == place).map(|(_, ok)| ok);
    let ok = aimed.map(|ok| ok.is_ok());
    let (shown, words) = match place {
        Place::Draft => {
            let draft = bench.draft.as_ref();
            let made = draft.and_then(|(draft, _)| {
                draft_item(draft, carried.0.creature, Id::stand_in(0x1EA7_0000))
            });
            let shown = draft_shown(made.as_ref(), icons.draft.clone(), ok);
            let words = match draft {
                Some((draft, name)) => {
                    let needs = needs_words(draft);
                    format!("Design: {name}. {needs} Click to take it off.")
                }
                None => "The design: choose one on the Designs tab and press Use. Gems \
                    are cut, and stones reset, without one: drop them on the boxes."
                    .to_owned(),
            };
            (shown, words)
        }
        Place::Input(..) => {
            let input = in_place(bench, place);
            let item = input.and_then(|input| to_hand(&carried.0, &shop.0.storage, input.id));
            let stack = item.map(|item| (item, item.count()));
            let shown = space_shown(stack, icons.gems.clone(), ok);
            (shown, tip(stack.is_some()))
        }
    };
    let words = match aimed {
        Some(Err(why)) => why.to_owned(),
        _ => words,
    };
    let at = match place {
        Place::Draft => ("draft", 0),
        Place::Input(step, n) => ("input", step * 100 + n),
    };
    row.spawn((
        shown,
        SpaceNode(place),
        HoverTip(words),
        Solid,
        id(at.0, at.1),
    ));
}

/// The empty place at the end of `row`, gold while a step would go there;
/// the top row's shows what the last run made, once there is something.
fn end_place(cell: &mut ChildSpawnerCommands, row: Row, aimed: bool, bench: &Bench) {
    let words = match row {
        Row::Bottom => "Drop a step here for the bottom row: a necklace's ornament",
        _ => "Drop a step here, or click a tool to add it here",
    };
    let index = usize::from(row == Row::Bottom);
    let end = (EndNode(row), id("end", index));
    let made = bench.made.as_ref().filter(|_| row == Row::Top && !aimed);
    let Some(made) = made else {
        spawn_place(cell, (aimed.then_some(true), words), end);
        return;
    };
    let node = Node {
        width: px(TOOL),
        height: px(TOOL),
        ..default()
    };
    let octagon = Octagon {
        width: 1.0,
        ..Octagon::new(GRID_COLOUR, GRID_LINE)
    };
    let shown = (Solid, HoverTip(words.to_owned()));
    (cell.spawn((node, octagon, end, shown))).with_children(|inside| spawn_picture(inside, made));
}

/// A cell of the grid at `column`, `row`, `height` rows tall.
fn cell_node(column: u8, row: u8, height: u8) -> Node {
    Node {
        grid_column: GridPlacement::start(i16::from(column) + 1),
        grid_row: GridPlacement::start_span(i16::from(row) + 1, u16::from(height)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    }
}

/// A row of tools, 8 apart.
fn row_node() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(8),
        min_height: px(TOOL),
        ..default()
    }
}

/// A step's boxes, two to a row under its tool.
fn spaces_node() -> Node {
    Node {
        width: px(COLUMN),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}
