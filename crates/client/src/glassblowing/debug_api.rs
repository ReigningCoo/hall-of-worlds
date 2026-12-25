//! `client.glassblowing`: the Glassblowing panel's row, after opening the
//! panel, setting its steps, using a form from the Forms tab (by its row),
//! putting a stack in a box (or emptying one), swapping two boxes, and
//! setting the count and the mould, if asked; as dragging would, so the
//! panel can be tested by id. It answers the carried stacks a box takes,
//! what one run would make and the workshop. Start and the count's buttons
//! are pressed with `client.ui.press` (`glassblowing/start`). See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::glassblowing::Tool;
use shared::id::Id;
use shared::recipe::{Entry, Own};

use super::OpenGlassblowing;
use super::bench::{Bench, Station};
use super::checker::Checker;
use super::forms::{Forms, use_form};
use super::limits::kind_of;
use super::refusals::unready_words;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::words::{melt_grams, product_item, product_name};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.glassblowing", glassblowing);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GlassblowingParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied: `"GlassPot"`, `"BlowingIron"`, `"Lehr"`.
    steps: Option<Vec<Tool>>,
    /// Uses the form in this row of the Forms tab; `-1` takes the form off.
    form: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
    /// Blown into a mould.
    mould: Option<bool>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn glassblowing(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    checker: Checker,
    forms: Res<Forms>,
    mut open: MessageWriter<OpenGlassblowing>,
) -> BrpResult {
    let asked: GlassblowingParams = params(request)?;
    let carried = &checker.carried.0;
    if asked.open && !bench.is_open() {
        open.write(OpenGlassblowing);
    }
    if let Some(steps) = asked.steps {
        bench.steps = steps.into_iter().map(Station::new).collect();
        bench.made = None;
    }
    match asked.form {
        Some(row) if row < 0 => bench.draft = None,
        Some(row) => match forms.listed.get(row as usize) {
            Some(Entry::Own(Own::Draft { draft, name, .. })) => {
                use_form(&mut bench, *draft, name.clone())
            }
            _ => {
                return Err(refused(format!(
                    "No form in row {row} (open the Forms tab first)"
                )));
            }
        },
        None => {}
    }
    if let Some(PutParams { space, stack }) = asked.put {
        let place = place_named(&space).ok_or_else(|| refused(format!("No box {space}")))?;
        match stack {
            Some(id) => {
                if let Err(why) = fits(&bench, carried, place, id) {
                    return Err(refused(format!("{space} doesn't take {id}: {why}")));
                }
                drop_in(&mut bench, carried, place, id);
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
    if let Some(mould) = asked.mould {
        bench.mould = mould;
    }
    let checked = checker.check(&bench);
    let makes = match &checked {
        Ok(checked) => product_item(checked, carried.creature)
            .map_or("nothing".to_owned(), |item| {
                product_name(&item, melt_grams(checked))
            }),
        Err(why) => unready_words(*why),
    };
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "step": format!("{:?}", station.step),
                "inputs": (station.inputs.0.iter())
                    .map(|input| json!({"stack": input.id, "as": format!("{:?}", input.kind)}))
                    .collect::<Vec<Value>>(),
            })
        })
        .collect();
    let takes: Vec<Value> = (carried.items.iter())
        .filter_map(|placed| {
            let kind = kind_of(carried, placed.item.id).ok()?;
            Some(json!({"id": placed.item.id, "name": placed.item.name(), "as": format!("{kind:?}")}))
        })
        .collect();
    let works = &checker.works.0;
    Ok(json!({
        "open": bench.is_open(),
        "form": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "forms": forms.listed.len(),
        "steps": steps,
        "count": bench.count,
        "mould": bench.mould,
        "bench": works.bench_at(),
        "lit": works.lit,
        "town": works.town,
        "carried": takes,
        "makes": makes,
        "chance": checked.as_ref().ok().map(|checked| checked.planned().chance),
        "most_runs": checker.most_runs(&bench, checked.as_ref().ok()),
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
