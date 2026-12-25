//! `client.leatherwork`: the Leatherwork panel's row, after opening the
//! panel, setting its steps, using a template from the Templates tab (by
//! its row), putting a stack in a box (or emptying one), swapping two
//! boxes, and setting the count and Parchment, if asked; as dragging would,
//! so the panel can be tested by id. It answers the carried stacks a box
//! takes, what one run would make, the workshop and the Vat's hides. Start
//! and the count's buttons are pressed with `client.ui.press`
//! (`leatherwork/start`), Take out with `leatherwork/take`. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;
use shared::recipe::{Entry, Own};

use super::OpenLeatherwork;
use super::bench::{Bench, Station, Step};
use super::checker::Checker;
use super::limits::kind_of;
use super::refusals::unready_words;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::templates::{Templates, use_template};
use super::vat::{Vat, hide_line};
use super::words::{planned, product_item, product_name};
use crate::common::ServerClock;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.leatherwork", leatherwork);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LeatherworkParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied: `{"Tool": "RoundKnife"}`, `"Vat"`.
    steps: Option<Vec<Step>>,
    /// Uses the template in this row of the Templates tab; `-1` takes the
    /// template off.
    template: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
    /// Ash makes Parchment.
    parchment: Option<bool>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn leatherwork(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    checker: Checker,
    (templates, vat, clock): (Res<Templates>, Res<Vat>, Res<ServerClock>),
    mut open: MessageWriter<OpenLeatherwork>,
) -> BrpResult {
    let asked: LeatherworkParams = params(request)?;
    let carried = &checker.carried.0;
    if asked.open && !bench.is_open() {
        open.write(OpenLeatherwork);
    }
    if let Some(steps) = asked.steps {
        bench.steps = steps.into_iter().map(Station::new).collect();
        bench.made = None;
    }
    match asked.template {
        Some(row) if row < 0 => bench.draft = None,
        Some(row) => match templates.listed.get(row as usize) {
            Some(Entry::Own(Own::Draft { draft, name, .. })) => {
                use_template(&mut bench, *draft, name.clone())
            }
            _ => {
                return Err(refused(format!(
                    "No template in row {row} (open the Templates tab first)"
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
    if let Some(parchment) = asked.parchment {
        bench.parchment = parchment;
    }
    let checked = checker.check(&bench);
    let makes = match &checked {
        Ok(checked) => product_item(checked, carried.creature)
            .map_or("nothing".to_owned(), |item| product_name(&item)),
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
    let shop = &checker.shop.0;
    let minute = clock.minutes as u64;
    let hides: Vec<String> = vat.hides().iter().map(|h| hide_line(h, minute)).collect();
    Ok(json!({
        "open": bench.is_open(),
        "template": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "templates": templates.listed.len(),
        "steps": steps,
        "count": bench.count,
        "parchment": bench.parchment,
        "bench": shop.bench.as_ref().map(|(at, _)| *at),
        "tannery": shop.tannery,
        "town": shop.town,
        "vat": hides,
        "carried": takes,
        "makes": makes,
        "chance": checked.as_ref().ok().map(|checked| planned(checked).chance),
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
