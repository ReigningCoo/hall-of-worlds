//! `client.pottery`: the Pottery panel's row, after opening the panel,
//! setting its steps, using a form from the Forms tab (by its row), putting
//! a stack in a box (or emptying one), swapping two boxes, and setting the
//! count, if asked; as dragging would, so the panel can be tested by id.
//! It answers the carried stacks a box takes, what one run would make and
//! the workshop. Start and the count's buttons are pressed with
//! `client.ui.press` (`pottery/start`). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;
use shared::pottery::Tool;
use shared::recipe::{Entry, Own};

use super::OpenPottery;
use super::bench::{Bench, Station};
use super::checker::Checker;
use super::forms::{Forms, use_form};
use super::limits::kind_of;
use super::refusals::unready_words;
use super::side::where_id;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::words::{planned, product_item, product_name};
use crate::common::Wording;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.pottery", pottery);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PotteryParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied: `"WedgingWire"`, `"Wheel"`, `"TurningTool"`,
    /// `"GlazeMop"`, `"Kiln"`.
    steps: Option<Vec<Tool>>,
    /// Uses the form in this row of the Forms tab; `-1` takes the form off.
    form: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn pottery(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    checker: Checker,
    (forms, wording): (Res<Forms>, Res<Wording>),
    mut open: MessageWriter<OpenPottery>,
) -> BrpResult {
    let asked: PotteryParams = params(request)?;
    let carried = &checker.carried.0;
    if asked.open && !bench.is_open() {
        open.write(OpenPottery);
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
    let lang = &wording.0;
    let checked = checker.check(&bench);
    let makes = match &checked {
        Ok(checked) => product_item(checked, carried.creature)
            .map_or("nothing".to_owned(), |item| product_name(&item)),
        Err(why) => unready_words(*why, lang),
    };
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "step": format!("{:?}", station.tool),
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
    Ok(json!({
        "open": bench.is_open(),
        "form": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "forms": forms.listed.len(),
        "steps": steps,
        "count": bench.count,
        "bench": shop.bench,
        "wheel": shop.wheel,
        "kiln": shop.kiln,
        "lit": shop.lit,
        "town": shop.town,
        "where": where_id(shop),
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
