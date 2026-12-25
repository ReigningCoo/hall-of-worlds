//! A jewellery process's chance and least quality, on the crafting rules'
//! sums (`craft`): the chance by this process's steps and the Jewellery
//! skill, one halving more for a slow cut; quality from the pieces' least
//! (a blank's materials), every step's sub-skill and tool (the Lap the
//! Lapidary Wheel's own, as Woodwork's Lathe), 10% more at a bench. A cut
//! stone is held to its rough's quality (`cut_gem`). Blanks each go by their
//! own row, so making them together or apart comes to the same.

use super::{Cutting, JEWELLERY, JewelJob, JewelStep, JewelWork, Row};
use crate::craft::{Planned, WorkHistory, chance, least_quality, outcome, sub_root};
use crate::crafting_bench::Craft;
use crate::herb::{skill_percent, skill_value};
use crate::item::{Item, ItemKind, Quality};
use crate::skill::Skills;

/// A piece's quality as a material: a blank's materials', anything else
/// its own (none as Common).
fn as_material(item: &Item) -> Quality {
    match item.work() {
        Some(work) => work.materials,
        None => item.quality.unwrap_or_default(),
    }
}

/// The history the process starts from: its blanks' merged.
pub fn history_before(work: &JewelWork) -> WorkHistory {
    let mut history = WorkHistory::default();
    for piece in [work.top, work.bottom].into_iter().flatten() {
        if let Some(form) = piece.work() {
            history.merge(&form.history);
        }
    }
    history
}

/// Adds `steps` to `history` for a crafter with `skills`.
fn add_steps<'a>(
    history: &mut WorkHistory,
    steps: impl IntoIterator<Item = &'a JewelStep>,
    skills: &Skills,
) {
    for step in steps {
        let root = sub_root(skills, step.tool.sub_skill());
        match step.tool.item() {
            Some(kind) => history.add_step(kind, root, step.quality),
            None => history.add_bench_step(Craft::LapidaryWheel, root),
        }
    }
}

/// The top and bottom rows' own histories, as their blanks keep them: what
/// each piece had been through, and its row's steps.
pub fn row_histories(work: &JewelWork, skills: &Skills) -> [WorkHistory; 2] {
    [(work.top, Row::Top), (work.bottom, Row::Bottom)].map(|(piece, row)| {
        let before = piece.and_then(Item::work);
        let mut history = before.map_or_else(WorkHistory::default, |form| form.history.clone());
        let steps = work.steps.iter().filter(|step| step.row == row);
        add_steps(&mut history, steps, skills);
        history
    })
}

/// The least quality of the blanks a making that stops short gives: the
/// poorest row's, each by its own piece and history.
fn blanks_quality(work: &JewelWork, chance: u32, skills: &Skills) -> Quality {
    let rows = [(work.top, Row::Top), (work.bottom, Row::Bottom)];
    (rows.into_iter().zip(row_histories(work, skills)))
        .filter(|((_, row), _)| work.steps.iter().any(|step| step.row == *row))
        .filter_map(|((piece, _), history)| {
            Some(least_quality(
                as_material(piece?),
                chance,
                &history,
                work.bench,
            ))
        })
        .min()
        .unwrap_or_default()
}

/// What a checked process comes to for a crafter with `skills`, before the
/// server's rolls.
pub fn plan_jewellery(work: &JewelWork, job: &JewelJob, skills: &Skills) -> Planned {
    let skill = skill_percent(skill_value(skills, JEWELLERY));
    let extra = match job {
        JewelJob::Cut {
            cutting: Cutting::Slow,
            ..
        } => 1,
        _ => 0,
    };
    let chance = chance(skill, work.steps.len() as u32, extra);
    let mut history = history_before(work);
    add_steps(&mut history, work.steps, skills);
    let materials = match job {
        JewelJob::Make { .. } => [work.top, work.bottom]
            .into_iter()
            .flatten()
            .filter(|item| item.kind != ItemKind::LeatherCord)
            .map(as_material)
            .min()
            .unwrap_or_default(),
        _ => Quality::Common,
    };
    let quality = match job {
        JewelJob::Make {
            finishing: false, ..
        } => blanks_quality(work, chance, skills),
        _ => least_quality(materials, chance, &history, work.bench),
    };
    Planned {
        chance,
        history,
        quality,
    }
}

/// The server's rolls on a plan (`craft::outcome`): `None` when it fails.
pub fn rolled(planned: &Planned, chance_roll: u32, luck_roll: u32) -> Option<Quality> {
    outcome(planned, chance_roll, luck_roll)
}
