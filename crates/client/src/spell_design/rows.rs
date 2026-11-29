//! Drawing the panel's canvases: along the top the tools (every where, those
//! not yet unlocked pale; the effects in sections by the skill they come
//! under: `PieceNode`), the filters' toggles (`toggles.rs`), and the steps
//! (`steps.rs`). Drawn again whenever the design, the skills or a drag's aim
//! changes.

use bevy::prelude::*;
use shared::lang::Lang;
use shared::skill::{SkillId, Skills};
use shared::spell::{Effect, Step, Where, unlocked_wheres};

use super::draft::Draft;
use super::drag::DesignAim;
use super::nodes::{id, spawn_words};
use super::piece::{Piece, capitalised};
use super::steps::draw_steps;
use super::toggles::draw_toggles;
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::craft_panel::spawn_tool;

/// The top canvas.
#[derive(Component)]
pub(super) struct PiecesRow;

/// The filters' canvas, over the steps.
#[derive(Component)]
pub(super) struct FiltersRow;

/// The steps' canvas.
#[derive(Component)]
pub(super) struct StepsRow;

/// A tool along the top, and whether it is locked.
#[derive(Component, Clone, Copy)]
pub(super) struct PieceNode(pub(super) Piece, pub(super) bool);

/// How wide a line's heading is.
const HEADING: f32 = 80.0;

/// A canvas just built.
type NewRow = Or<(Added<PiecesRow>, Added<FiltersRow>, Added<StepsRow>)>;

/// The effects in sections by the branch of Magic they come under (the
/// second part of their skill's path: Arcane, Divine, Insight), in the skill
/// tree's order, each in `Effect::ALL`'s, so a new branch makes its own.
pub(super) fn effect_sections() -> Vec<(String, Vec<Effect>)> {
    let mut sections: Vec<(Option<SkillId>, String, Vec<Effect>)> = Vec::new();
    for effect in Effect::ALL {
        let branch = effect.skill_path().split('/').nth(1).unwrap_or("magic");
        let heading = capitalised(branch);
        match sections.iter_mut().find(|(_, name, _)| *name == heading) {
            Some((_, _, effects)) => effects.push(effect),
            None => {
                let node = SkillId::find(&format!("magic/{branch}"));
                sections.push((node, heading, vec![effect]));
            }
        }
    }
    sections.sort_by_key(|(node, ..)| *node);
    let sections = sections.into_iter();
    sections
        .map(|(_, heading, effects)| (heading, effects))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rows(
    draft: Res<Draft>,
    (sheet, aim, assets, wording): (
        Res<CharacterSheet>,
        Res<DesignAim>,
        Res<AssetServer>,
        Res<Wording>,
    ),
    top: Query<Entity, With<PiecesRow>>,
    filters: Query<Entity, With<FiltersRow>>,
    steps: Query<Entity, With<StepsRow>>,
    added: Query<(), NewRow>,
    mut commands: Commands,
) {
    let changed = draft.is_changed() || sheet.is_changed() || aim.is_changed();
    if !(changed || !added.is_empty()) {
        return;
    }
    let skills = &sheet.0.skills;
    let unlocked = unlocked_wheres(Some(skills));
    for row in &top {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            row.spawn(column()).with_children(|lines| {
                let wheres = Where::ALL.into_iter().enumerate();
                let wheres = wheres.map(|(at, place)| (Piece::Where(place), at >= unlocked));
                line(lines, "Where", wheres, (skills, &assets, &wording.0));
                for (heading, effects) in effect_sections() {
                    let effects = effects.into_iter().map(|e| (Piece::Effect(e), false));
                    line(lines, &heading, effects, (skills, &assets, &wording.0));
                }
            });
        });
    }
    let first_where = matches!(draft.steps.first(), Some(Step::Where(_)));
    for row in &filters {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            draw_toggles(row, draft.filters, first_where, &assets);
        });
    }
    for row in &steps {
        commands.entity(row).despawn_related::<Children>();
        commands.entity(row).with_children(|row| {
            draw_steps(
                row,
                (&draft.steps, draft.filters, unlocked),
                &aim,
                (skills, &assets, &wording.0),
            );
        });
    }
}

/// A headed line of tools, each `(piece, locked)`.
fn line(
    lines: &mut ChildSpawnerCommands,
    heading: &str,
    pieces: impl Iterator<Item = (Piece, bool)>,
    (skills, assets, lang): (&Skills, &AssetServer, &Lang),
) {
    lines.spawn(row_node()).with_children(|line| {
        spawn_words(line, heading, Some(HEADING));
        for (piece, locked) in pieces {
            let (name, at) = piece.id();
            let marks = (PieceNode(piece, locked), id(name, at));
            spawn_tool(
                line,
                piece.tool(locked, (skills, assets, lang)),
                false,
                marks,
            );
        }
    });
}

/// Lines one under another.
fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(4),
        ..default()
    }
}

/// A line of tools, 4 apart.
fn row_node() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: px(4),
        ..default()
    }
}
