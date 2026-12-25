//! `client.smithing`: the Smithing panel's row, after opening the panel,
//! setting its steps, using a pattern from the Patterns tab (by its row),
//! putting a stack in a box (or emptying one), swapping two boxes, and
//! setting the count and the folds, if asked; as dragging would, so the
//! panel can be tested by id. It answers the carried stacks a box takes
//! (ingots, blanks, kindling, quench bottles), what one run would make and
//! the smithy. Start and the count's buttons are pressed with
//! `client.ui.press` (`smithing/start`). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;
use shared::recipe::{Entry, Own};
use shared::smithing::Step;

use super::OpenSmithing;
use super::bench::{Bench, Station};
use super::here::Forge;
use super::limits::kind_of;
use super::patterns::{Patterns, use_pattern};
use super::refusals::unready_words;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::words::{product_item, product_name};
use crate::character::CharacterSheet;
use crate::inventory::Carried;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.smithing", smithing);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SmithingParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied, by name (`"Forge"`, `"Swage"`, `"WeaveMail"`).
    steps: Option<Vec<Step>>,
    /// Uses the pattern in this row of the Patterns tab; `-1` takes the
    /// pattern off.
    pattern: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
    folds: Option<u8>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn smithing(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    (carried, forge, sheet): (Res<Carried>, Res<Forge>, Res<CharacterSheet>),
    patterns: Res<Patterns>,
    mut open: MessageWriter<OpenSmithing>,
) -> BrpResult {
    let asked: SmithingParams = params(request)?;
    if asked.open && !bench.is_open() {
        open.write(OpenSmithing);
    }
    if let Some(steps) = asked.steps {
        bench.steps = steps.into_iter().map(Station::new).collect();
        bench.made = None;
    }
    match asked.pattern {
        Some(row) if row < 0 => bench.draft = None,
        Some(row) => match patterns.listed.get(row as usize) {
            Some(Entry::Own(Own::Draft { draft, name, .. })) => {
                use_pattern(&mut bench, *draft, name.clone())
            }
            _ => {
                return Err(refused(format!(
                    "No pattern in row {row} (open the Patterns tab first)"
                )));
            }
        },
        None => {}
    }
    if let Some(PutParams { space, stack }) = asked.put {
        let place = place_named(&space).ok_or_else(|| refused(format!("No box {space}")))?;
        match stack {
            Some(id) => {
                if let Err(why) = fits(&bench, &carried.0, place, id) {
                    return Err(refused(format!("{space} doesn't take {id}: {why}")));
                }
                drop_in(&mut bench, &carried.0, place, id);
            }
            None => super::spaces::put(&mut bench, place, None),
        }
    }
    if let Some((from, to)) = asked.swap {
        let boxed = |name: &str| match place_named(name) {
            Some(Place::Input(step, n)) => Ok((step, n)),
            _ => Err(refused(format!("No box {name}"))),
        };
        let boxes = (boxed(&from)?, boxed(&to)?);
        if let Err(why) = swap_fits(&bench, boxes) {
            return Err(refused(format!("{from} can't go to {to}: {why}")));
        }
        swap_boxes(&mut bench, boxes);
    }
    if let Some(count) = asked.count {
        bench.count = count.max(1);
    }
    if let Some(folds) = asked.folds {
        bench.folds = folds;
    }
    let checked = bench.check(&carried.0, &forge.0, &sheet.0.skills);
    let makes = match &checked {
        Ok(checked) => product_item(checked, carried.0.creature)
            .map_or("nothing".to_owned(), |item| product_name(&item)),
        Err(why) => unready_words(*why),
    };
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "step": station.step,
                "inputs": (station.inputs.0.iter())
                    .map(|input| json!({"stack": input.id, "as": format!("{:?}", input.kind)}))
                    .collect::<Vec<Value>>(),
            })
        })
        .collect();
    let takes: Vec<Value> = (carried.0.items.iter())
        .filter_map(|placed| {
            let kind = kind_of(&carried.0, placed.item.id).ok()?;
            Some(json!({"id": placed.item.id, "name": placed.item.name(), "as": format!("{kind:?}")}))
        })
        .collect();
    let smithy = &forge.0;
    Ok(json!({
        "open": bench.is_open(),
        "pattern": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "patterns": patterns.listed.len(),
        "steps": steps,
        "count": bench.count,
        "folds": bench.folds,
        "forge": smithy.bench_at(),
        "town": smithy.town,
        "lit": smithy.heat.lit,
        "carried": takes,
        "makes": makes,
        "chance": checked.as_ref().ok().map(|checked| checked.planned.chance),
        "seconds": checked.as_ref().ok().map(|checked| checked.seconds),
        "most_runs": bench.most_runs((&carried.0, &forge.0, &sheet.0.skills), checked.as_ref().ok()),
        "running": bench.running.as_ref().map(|running| running.started),
        "made": bench.made.as_ref().map(|item| format!("{:?} {}", item.quality, item.name())),
    }))
}

/// A box by its widget id's name.
fn place_named(name: &str) -> Option<Place> {
    if name == "draft" {
        return Some(Place::Draft);
    }
    let (kind, at) = name.split_once('.')?;
    let at: usize = at.parse().ok()?;
    (kind == "input").then_some(Place::Input(at / 100, at % 100))
}
