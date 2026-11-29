//! Drawing the panel's two rows into their canvases: along the top, every
//! apparatus (`ApparatusNode`), those whose sub-skill the character doesn't
//! know yet pale and locked; under it, the process: each step's tool
//! (`StepNode`) with its drop spaces under it (`SpaceNode`; the first
//! step's start with the source's, a loaded formula's ghosts after them:
//! `ghost_look`), and a last place (`EndNode`) for a new
//! step, where what the last run made is shown. Tools are outlined red when
//! not carried (or past the steps allowed), else in the quality of the
//! apparatus used: the bench's first, else the best carried. Drawn again
//! whenever the process, what is carried, the skills or a drag's aim
//! changes.

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, Apparatus, steps_allowed};
use shared::item::{Inventory, Quality};
use shared::skill::{SkillId, Skills};

use super::bench::Bench;
use super::boxes::{COLUMN, FORM, apparatus_look, does_id, id, locked_look};
use super::drag::{BenchAim, Dragging};
use super::ghost_look::{Naming, ghost_shown, source_missing_tip};
use super::limits::{SOURCE_TIP, tip};
use super::spaces::{Place, SpaceIcons, ghost_places, in_place, places};
use crate::character::CharacterSheet;
use crate::common::{BenchHere, HerbTable, Wording};
use crate::craft_panel::{
    Octagon, TOOL, space_shown, spawn_insert_mark, spawn_picture, spawn_running, spawn_step,
    spawn_tool, tool_tip,
};
use crate::dom::Solid;
use crate::inventory::Carried;
use crate::widgets::{GRID_COLOUR, GRID_LINE, HoverTip, ToolEdge};

/// The top row's canvas.
#[derive(Component)]
pub(super) struct ApparatusRow;

/// The process row's canvas.
#[derive(Component)]
pub(super) struct ProcessRow;

/// An apparatus in the top row, and whether it is locked (its sub-skill
/// not known yet: neither clicked nor dragged).
#[derive(Component, Clone, Copy)]
pub(super) struct ApparatusNode(pub(super) Apparatus, pub(super) bool);

/// A step's tool in the process row.
#[derive(Component, Clone, Copy)]
pub(super) struct StepNode(pub(super) usize);

/// The place after the last step.
#[derive(Component)]
pub(super) struct EndNode;

/// A drop space.
#[derive(Component, Clone, Copy)]
pub(super) struct SpaceNode(pub(super) Place);

/// The apparatus whose sub-skills are known, in `Apparatus::ALL`'s order.
pub(super) fn known_apparatus(skills: &Skills) -> Vec<Apparatus> {
    let knows = |a: &Apparatus| SkillId::find(a.sub_skill()).is_some_and(|id| skills.knows(id));
    Apparatus::ALL.into_iter().filter(knows).collect()
}

/// A canvas just built.
type NewRow = Or<(Added<ApparatusRow>, Added<ProcessRow>)>;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rows(
    mut bench: ResMut<Bench>,
    (carried, sheet, here): (Res<Carried>, Res<CharacterSheet>, Res<BenchHere>),
    (aim, icons, wording): (Res<BenchAim>, Res<SpaceIcons>, Res<Wording>),
    table: Res<HerbTable>,
    top: Query<Entity, With<ApparatusRow>>,
    process: Query<Entity, With<ProcessRow>>,
    added: Query<(), NewRow>,
    mut commands: Commands,
) {
    if carried.is_changed() {
        let carried = &carried.0;
        let gone = bench.stacks().any(|id| carried.find(id).is_none());
        if gone {
            bench.keep_carried(|id| carried.find(id).is_some());
        }
        if bench.missing_any(carried) && !bench.is_running() {
            bench.top_up(carried);
        }
    }
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    if !(changed || here.is_changed() || aim.is_changed() || !added.is_empty()) {
        return;
    }
    let known = known_apparatus(&sheet.0.skills);
    let used = |apparatus: Apparatus| used_quality(apparatus, &here, &carried.0);
    for row in &top {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            row.spawn(row_node()).with_children(|row| {
                for apparatus in Apparatus::ALL {
                    let locked = !known.contains(&apparatus);
                    let marks = (
                        ApparatusNode(apparatus, locked),
                        id("kit", apparatus.index()),
                    );
                    if locked {
                        spawn_tool(row, locked_look(apparatus, &wording.0), false, marks);
                        continue;
                    }
                    let kind = apparatus.item();
                    let carried = kind.is_some_and(|kind| carried.0.count_of(kind) > 0);
                    let on_bench = kind.zip(here.tools()).is_some_and(|(k, t)| t.has(k));
                    let tip = match (on_bench, carried) {
                        (true, _) => format!("{} (on the bench)", apparatus.name()),
                        (false, true) => apparatus.name().to_owned(),
                        (false, false) => format!("{} (not carried)", apparatus.name()),
                    };
                    let tip = tool_tip(&tip, does_id(apparatus), &wording.0);
                    let edge = ToolEdge::of(used(apparatus));
                    spawn_tool(row, apparatus_look(apparatus, edge, tip), false, marks);
                }
            });
        });
    }
    let allowed = steps_allowed(AlchemySkills::of(&sheet.0.skills).alchemy_percent()) as usize;
    for row in &process {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            row.spawn(row_node()).with_children(|row| {
                let draw: ProcessDraw = (&bench, &carried.0, &used);
                let naming = (&table.0, &sheet.0.fungi, &wording.0);
                draw_process(row, draw, allowed, (&aim, &icons, naming));
            });
        });
    }
}

/// The quality of the apparatus a step would use: the one on the bench the
/// player is at, else the best carried; `None` when neither has one.
fn used_quality(apparatus: Apparatus, here: &BenchHere, carried: &Inventory) -> Option<Quality> {
    let Some(kind) = apparatus.item() else {
        return Some(Quality::Common);
    };
    let on_bench = here.tools().and_then(|tools| tools.tool(kind));
    match on_bench {
        Some(tool) => Some(tool.quality.unwrap_or(Quality::Common)),
        None => carried.best_quality_of(|k| k == kind),
    }
}

/// What the process row is drawn from: the bench, what is carried, and the
/// quality of the apparatus each step would use.
type ProcessDraw<'a> = (
    &'a Bench,
    &'a Inventory,
    &'a dyn Fn(Apparatus) -> Option<Quality>,
);

/// The steps with their spaces (the source's first), and the end place.
fn draw_process(
    row: &mut ChildSpawnerCommands,
    (bench, carried, used): ProcessDraw,
    allowed: usize,
    (aim, icons, naming): (&BenchAim, &SpaceIcons, Naming),
) {
    let space = |row: &mut ChildSpawnerCommands, place: Place, at: UiIdAt| {
        let stack = in_place(bench, place).and_then(|id| carried.find(id));
        let aimed = aim.space.filter(|(on, _)| *on == place).map(|(_, ok)| ok);
        let stack = stack.map(|item| (item, item.count()));
        let (icon, ok) = (icons.of(place, bench), aimed.map(|ok| ok.is_ok()));
        let missing = place == Place::Source && bench.source_missing();
        let mut shown = space_shown(stack, icon.clone(), ok.or(missing.then_some(false)));
        let mut ghost_tip = None;
        if let Place::Ghost(step, n) = place
            && let Some((ghost, tip)) = ghost_shown((bench, carried), (step, n), (ok, icon), naming)
        {
            (shown, ghost_tip) = (ghost, Some(tip));
        }
        let words = match (place, aimed) {
            (_, Some(Err(why))) => why.to_owned(),
            (Place::Ghost(..), _) => ghost_tip.unwrap_or_default(),
            (Place::Source, _) => source_missing_tip(bench).unwrap_or(SOURCE_TIP.to_owned()),
            (Place::Input(step, _), _) => {
                let apparatus = bench.steps.get(step).map(|s| s.apparatus);
                (apparatus.map(|a| tip(a, stack.is_some()))).unwrap_or_default()
            }
        };
        let tip = HoverTip(words);
        row.spawn((shown, SpaceNode(place), tip, Solid, id(at.0, at.1)));
    };
    let insert = aim.insert.filter(|_| aim.dragging.is_some());
    for (at, station) in bench.steps.iter().enumerate() {
        if insert == Some(at) {
            spawn_insert_mark(row);
        }
        let dragged = aim.dragging == Some(Dragging::Step(at));
        row.spawn(column()).with_children(|column| {
            let over = at >= allowed;
            let tip = match over {
                true => format!(
                    "{}: past the steps allowed, halving the chance",
                    station.apparatus.name()
                ),
                false if used(station.apparatus).is_none() => {
                    format!("{} (not carried)", station.apparatus.name())
                }
                false => station.apparatus.name().to_owned(),
            };
            let marks = (StepNode(at), id("step", at));
            let edge = match over {
                true => ToolEdge::MISSING,
                false => ToolEdge::of(used(station.apparatus)),
            };
            let mut look = apparatus_look(station.apparatus, edge, tip);
            if dragged {
                look.item = None;
            }
            spawn_step(column, (look, 1), false, marks, |inside| {
                spawn_running(inside, FORM, at)
            });
            column.spawn(spaces_node()).with_children(|spaces| {
                // A stored Paste, Ointment or Powder to start from goes in
                // with the first step's.
                if at == 0 {
                    space(spaces, Place::Source, ("source", 0));
                }
                for place in places(at, station) {
                    space(spaces, place, place_id(place));
                }
                for place in ghost_places(at, station, carried) {
                    space(spaces, place, place_id(place));
                }
            });
        });
    }
    if insert == Some(bench.steps.len()) {
        spawn_insert_mark(row);
    }
    let tip = HoverTip("Drop an apparatus here".to_owned());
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

/// A widget id's name and index.
type UiIdAt = (&'static str, usize);

/// A space's id: `alchemy/input.<step × 100 + n>`, `ghost.<step × 100 + n>`,
/// `source.0`.
fn place_id(place: Place) -> UiIdAt {
    match place {
        Place::Source => ("source", 0),
        Place::Input(step, n) => ("input", step * 100 + n),
        Place::Ghost(step, n) => ("ghost", step * 100 + n),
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

/// A step: its tool with its spaces under it.
fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4),
        ..default()
    }
}

/// A step's spaces, two to a row under its tool.
fn spaces_node() -> Node {
    Node {
        width: px(COLUMN),
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}
