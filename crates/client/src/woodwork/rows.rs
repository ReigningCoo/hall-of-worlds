//! Drawing the panel's two rows into their canvases: along the top, every
//! tool (`ToolNode`), those whose sub-skill isn't known yet pale and
//! locked, the Lathe too away from a Workbench; under it, the row: each
//! step's tool (`StepNode`) with its boxes under it (`SpaceNode`; the first
//! step's start with the plan's), and a last place (`EndNode`) for a new
//! step, where what the last run made is shown. Tools are outlined red when
//! not to hand, else in the quality of the tool used (`used_quality`).
//! Drawn again whenever the row, what is to hand, the skills, the workshop
//! or a drag's aim changes.

use bevy::prelude::*;
use shared::id::Id;
use shared::woodwork::Tool;

use super::bench::Bench;
use super::drag::{BenchAim, Dragging};
use super::here::Shop;
use super::limits::{tip, to_hand};
use super::spaces::{Place, SpaceIcons, in_place, places};
use super::tools::{
    COLUMN, FORM, ToolIcons, does_id, id, locked_look, locked_why, tool_look, used_quality,
};
use super::words::needs_words;
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::craft_panel::{
    Octagon, TOOL, draft_item, draft_shown, space_shown, spawn_insert_mark, spawn_picture,
    spawn_running, spawn_step, spawn_tool, tool_tip,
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

/// A step's tool in the row.
#[derive(Component, Clone, Copy)]
pub(super) struct StepNode(pub(super) usize);

/// The place after the last step.
#[derive(Component)]
pub(super) struct EndNode;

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
    (&'a SpaceIcons, &'a ToolIcons),
);

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rows(
    mut bench: ResMut<Bench>,
    (carried, sheet, shop): (Res<Carried>, Res<CharacterSheet>, Res<Shop>),
    (aim, icons, wording): (Res<BenchAim>, Res<SpaceIcons>, Res<Wording>),
    tool_icons: Res<ToolIcons>,
    top: Query<Entity, With<ToolRow>>,
    steps: Query<Entity, With<StepRow>>,
    added: Query<(), NewRow>,
    mut commands: Commands,
) {
    if carried.is_changed() || shop.is_changed() {
        let to_hand = |id: Id| to_hand(&carried.0, &shop.0, id).is_some();
        if bench.stacks().any(|id| !to_hand(id)) {
            bench.keep_to_hand(to_hand);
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
                        let look = locked_look(tool, &why, &tool_icons, &wording.0);
                        spawn_tool(row, look, false, marks);
                        continue;
                    }
                    let quality = used_quality(tool, &carried.0, &shop.0);
                    let name = match quality {
                        Some(_) => tool.name().to_owned(),
                        None => format!("{} (not to hand)", tool.name()),
                    };
                    let tip = tool_tip(&name, does_id(tool), &wording.0);
                    let look = tool_look(tool, &tool_icons, ToolEdge::of(quality), tip);
                    spawn_tool(row, look, false, marks);
                }
            });
        });
    }
    for row in &steps {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            row.spawn(row_node()).with_children(|row| {
                draw_steps(row, (&bench, &carried, &shop, &aim, (&icons, &tool_icons)));
            });
        });
    }
}

/// The steps with their boxes (the plan's first), and the end place.
fn draw_steps(
    row: &mut ChildSpawnerCommands,
    (bench, carried, shop, aim, (icons, tool_icons)): Drawing,
) {
    let space = |row: &mut ChildSpawnerCommands, place: Place| {
        let aimed = aim.space.filter(|(on, _)| *on == place).map(|(_, ok)| ok);
        let ok = aimed.map(|ok| ok.is_ok());
        let (shown, words) = match place {
            Place::Draft => {
                let draft = bench.draft.as_ref();
                let made = draft.and_then(|(draft, _)| {
                    draft_item(draft, carried.0.creature, Id::stand_in(0xD4AF_0000))
                });
                let shown = draft_shown(made.as_ref(), icons.draft.clone(), ok);
                let words = match draft {
                    Some((draft, name)) => {
                        let needs = needs_words(draft.kind).unwrap_or_default();
                        format!("Plan: {name}. {needs} Click to take it off.")
                    }
                    None => "The plan: choose one on the Plans tab and press Use. With none, \
                        a Saw, Froe or Drawknife processes the wood in its box."
                        .to_owned(),
                };
                (shown, words)
            }
            Place::Input(..) => {
                let input = in_place(bench, place);
                let item = input.and_then(|input| to_hand(&carried.0, &shop.0, input.id));
                let stack = item.map(|item| (item, item.count()));
                let shown = space_shown(stack, icons.wood.clone(), ok);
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
    };
    let insert = aim.insert.filter(|_| aim.dragging.is_some());
    for (at, station) in bench.steps.iter().enumerate() {
        if insert == Some(at) {
            spawn_insert_mark(row);
        }
        let dragged = aim.dragging == Some(Dragging::Step(at));
        row.spawn(column()).with_children(|column| {
            let quality = used_quality(station.tool, &carried.0, &shop.0);
            let tip = match quality {
                Some(_) => station.tool.name().to_owned(),
                None => format!("{} (not to hand)", station.tool.name()),
            };
            let marks = (StepNode(at), id("step", at));
            let mut look = tool_look(station.tool, tool_icons, ToolEdge::of(quality), tip);
            if dragged {
                look.icon = Handle::default();
                look.item = None;
            }
            spawn_step(column, (look, 1), false, marks, |inside| {
                spawn_running(inside, FORM, at)
            });
            column.spawn(spaces_node()).with_children(|spaces| {
                if at == 0 {
                    space(spaces, Place::Draft);
                }
                for place in places(bench, at) {
                    space(spaces, place);
                }
            });
        });
    }
    if insert == Some(bench.steps.len()) {
        spawn_insert_mark(row);
    }
    let tip = HoverTip("Drop a tool here".to_owned());
    let node = Node {
        width: px(TOOL),
        height: px(TOOL),
        ..default()
    };
    let octagon = Octagon {
        width: 1.0,
        ..Octagon::new(GRID_COLOUR, GRID_LINE)
    };
    let end = (EndNode, id("end", 0), Solid, tip);
    row.spawn((node, octagon, end)).with_children(|inside| {
        if let Some(made) = &bench.made {
            spawn_picture(inside, made);
        }
    });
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

/// A step: its tool with its boxes under it.
fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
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
