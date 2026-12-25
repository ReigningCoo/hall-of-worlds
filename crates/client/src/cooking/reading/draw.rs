//! The recipe's grid, read only, drawn as the Cooking panel's
//! (`cooking::grid`): each step's tool box (a join two rows tall) with its
//! foods, liquids and water under it (a row's first step's starting with the
//! row's intermediate to start from, if any), each the kind's usual item with how many (liquids in
//! 100 ml, meat in 100 g, as the Cooking panel counts them). What is not to hand is red.

use bevy::prelude::*;
use shared::cooking::{Recipe, RecipeInput, RecipeStep};
use shared::item_text::KindToken;

use super::super::bench::Kind;
use super::super::boxes::tool_look;
use super::super::grid_nodes::{at, spaces_node};
use super::super::spaces::{ML_STEP, Place, SpaceIcons, shown_count};
use super::have::{Have, Naming, foods_named, input_token};
use crate::craft_panel::{space_shown, spawn_step};
use crate::dom::Solid;
use crate::widgets::{HoverTip, UiId};

/// The grid's canvas.
#[derive(Component)]
pub(super) struct RecipeGrid;

/// What the grid is drawn and named with.
#[derive(Clone, Copy)]
pub(super) struct Looks<'a> {
    pub(super) icons: &'a SpaceIcons,
    pub(super) naming: Naming<'a>,
}

/// Draws the whole grid into `canvas`.
pub(super) fn draw_recipe(
    commands: &mut Commands,
    canvas: Entity,
    (recipe, have): (&Recipe, &Have),
    looks: Looks,
) {
    let columns = (recipe.steps.iter())
        .map(|step| step.column + 1)
        .max()
        .unwrap_or(0);
    let rows = recipe.rows.max(1);
    let node = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::auto(u16::from(columns)),
        grid_template_rows: RepeatedGridTrack::auto(u16::from(rows)),
        column_gap: px(8),
        row_gap: px(8),
        justify_content: JustifyContent::Start,
        justify_items: JustifyItems::Start,
        ..default()
    };
    commands.entity(canvas).despawn_related::<Children>();
    commands.entity(canvas).with_children(|within| {
        within.spawn(node).with_children(|grid| {
            for (s, step) in recipe.steps.iter().enumerate() {
                draw_step(grid, (recipe, s, step), have, looks);
            }
        });
    });
}

/// The recipe's first step on `row` (the least column covering it).
fn first_in_row(recipe: &Recipe, row: usize) -> Option<usize> {
    let covers =
        |step: &RecipeStep| (step.row..step.row + step.height.max(1)).contains(&(row as u8));
    (recipe.steps.iter().enumerate())
        .filter(|(_, step)| covers(step))
        .min_by_key(|(_, step)| step.column)
        .map(|(at, _)| at)
}

/// A row's intermediate to start from, among its first step's spaces.
fn draw_source(
    spaces: &mut ChildSpawnerCommands,
    (recipe, row): (&Recipe, usize),
    have: &Have,
    looks: Looks,
) {
    let Some(Some(rest)) = recipe.sources.get(row) else {
        return;
    };
    let tip = format!("Your {}, to start the row from", rest.name().to_lowercase());
    let missing = !have.source(row);
    let icon = looks.icons.of(Place::Source(row as u8));
    let shown = space_shown(None, icon, missing.then_some(false));
    let marks = (HoverTip(with_missing(tip, missing)), Solid);
    spaces.spawn((shown, marks, UiId::new("recipe", "source").at(row)));
}

/// A step's tool box and its spaces, in its place.
fn draw_step(
    grid: &mut ChildSpawnerCommands,
    (recipe, s, step): (&Recipe, usize, &RecipeStep),
    have: &Have,
    looks: Looks,
) {
    let missing = !have.tool(s);
    let name = step.tool.name();
    let tip = match step.height > 1 {
        true => format!("{name}, joining both rows"),
        false => name.to_owned(),
    };
    let tip = with_missing(tip, missing);
    grid.spawn(at(step.column, step.row, step.height.max(1)))
        .with_children(|column| {
            let marks = UiId::new("recipe", "tool").at(s);
            let edge = have.tool_edge(s);
            let look = tool_look(step.tool, edge, tip, looks.icons);
            spawn_step(column, (look, step.height.max(1)), false, marks, |_| {});
            column.spawn(spaces_node()).with_children(|spaces| {
                for row in 0..recipe.sources.len() {
                    if first_in_row(recipe, row) == Some(s) {
                        draw_source(spaces, (recipe, row), have, looks);
                    }
                }
                for (i, input) in step.inputs.iter().enumerate() {
                    draw_input(spaces, (s, i, input), have, looks);
                }
            });
        });
}

/// One input's space: the kind's usual item and how many.
fn draw_input(
    spaces: &mut ChildSpawnerCommands,
    (s, i, input): (usize, usize, &RecipeInput),
    have: &Have,
    looks: Looks,
) {
    let item = input_token(input).as_ref().and_then(KindToken::stand_in);
    let (count, place, words) = match input {
        RecipeInput::Food { foods, count } => (
            *count,
            Place::Input(s, i),
            format!("{count} × {}", foods_named(foods, looks.naming)),
        ),
        RecipeInput::Liquid { foods, ml } => (
            ml.div_ceil(ML_STEP),
            Place::Input(s, i),
            format!("{ml} ml of {}", foods_named(foods, looks.naming)),
        ),
        RecipeInput::Weighed { foods, grams } => (
            shown_count(Kind::Weighed, *grams),
            Place::Input(s, i),
            format!("{grams} g of {}", foods_named(foods, looks.naming)),
        ),
        RecipeInput::Water { ml } => (
            ml.div_ceil(ML_STEP),
            Place::Input(s, i),
            format!("{ml} ml of water"),
        ),
    };
    let missing = !have.input(s, i);
    let stack = item.as_ref().map(|item| (item, count.max(1)));
    let shown = space_shown(stack, looks.icons.of(place), missing.then_some(false));
    let tip = HoverTip(with_missing(words, missing));
    let id = UiId::new("recipe", "input").at(s * 100 + i);
    spaces.spawn((shown, tip, Solid, id));
}

/// A tip, saying so when what it names is not to hand.
fn with_missing(tip: String, missing: bool) -> String {
    match missing {
        true => format!("{tip} (not to hand)"),
        false => tip,
    }
}
