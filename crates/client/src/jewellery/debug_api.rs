//! `client.jewellery`: the Jewellery panel's rows, after opening the panel,
//! setting its steps (each a tool and its row), joining or splitting one,
//! using a design from the Designs tab (by its row), putting a stack in a
//! box (or emptying one), swapping two boxes, and setting the count and the
//! Lap's cut, if asked; as dragging would, so the panel can be tested by
//! id. It answers the stacks a box takes, what one run would make and the
//! workshop. Start and the count's buttons are pressed with
//! `client.ui.press` (`jewellery/start`). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;
use shared::item_form::Cut;
use shared::jewellery::{Row, Tool};
use shared::recipe::{Entry, Own};

use super::OpenJewellery;
use super::bench::Bench;
use super::checker::Checker;
use super::designs::{Designs, use_design};
use super::limits::kind_of;
use super::refusals::unready_words;
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use super::words::{product_name, products};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.jewellery", jewellery);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct JewelleryParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied, each placed at the end of its row in turn:
    /// `[["Crucible", "Top"], ["Crucible", "Bottom"], ...]`.
    steps: Option<Vec<(Tool, Row)>>,
    /// Clicks the step at this place: a Blowpipe or Pliers joins both rows,
    /// the join splits.
    join: Option<usize>,
    /// Uses the design in this row of the Designs tab; `-1` takes the
    /// design off.
    design: Option<i64>,
    /// A stack put in a box by its widget id's name, `input.<step × 100 +
    /// n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One box dragged onto another (`input.<step × 100 + n>` each).
    swap: Option<(String, String)>,
    count: Option<u32>,
    /// The Lap's cut: `"Cabochon"`, `"Round"`, ...
    cut: Option<Cut>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn jewellery(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    checker: Checker,
    designs: Res<Designs>,
    mut open: MessageWriter<OpenJewellery>,
) -> BrpResult {
    let asked: JewelleryParams = params(request)?;
    let carried = &checker.carried.0;
    let shop = &checker.shop.0;
    let sources = (carried, &shop.storage[..]);
    if asked.open && !bench.is_open() {
        open.write(OpenJewellery);
    }
    if let Some(steps) = asked.steps {
        bench.steps.clear();
        bench.made = None;
        for (tool, row) in steps {
            let end = bench.drawn_in(row);
            if !bench.insert((row, end), tool) {
                return Err(refused(format!("{tool:?} can't go in the {row:?} row")));
            }
        }
    }
    if let Some(at) = asked.join
        && !bench.toggle_join(at)
    {
        return Err(refused(format!("Step {at} can't join or split")));
    }
    match asked.design {
        Some(row) if row < 0 => bench.draft = None,
        Some(row) => match designs.listed.get(row as usize) {
            Some(Entry::Own(Own::Draft { draft, name, .. })) => {
                use_design(&mut bench, *draft, name.clone())
            }
            _ => {
                return Err(refused(format!(
                    "No design in row {row} (open the Designs tab first)"
                )));
            }
        },
        None => {}
    }
    if let Some(PutParams { space, stack }) = asked.put {
        let place = place_named(&space).ok_or_else(|| refused(format!("No box {space}")))?;
        match stack {
            Some(id) => {
                if let Err(why) = fits(&bench, sources, place, id) {
                    return Err(refused(format!("{space} doesn't take {id}: {why}")));
                }
                drop_in(&mut bench, sources, place, id);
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
    if let Some(cut) = asked.cut {
        bench.cut = cut;
    }
    let checked = checker.check(&bench);
    let makes = match &checked {
        Ok(checked) => match products(checked, carried.creature) {
            made if made.is_empty() => "nothing".to_owned(),
            made => product_name(&made),
        },
        Err(why) => unready_words(*why),
    };
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "step": format!("{:?}", station.tool),
                "row": format!("{:?}", station.row),
                "inputs": (station.inputs.0.iter())
                    .map(|input| json!({"stack": input.id, "as": format!("{:?}", input.kind)}))
                    .collect::<Vec<Value>>(),
            })
        })
        .collect();
    let takes: Vec<Value> = (carried.items.iter().map(|placed| &placed.item))
        .chain(shop.storage.iter())
        .filter_map(|item| {
            let kind = kind_of(carried, &shop.storage, item.id).ok()?;
            Some(json!({"id": item.id, "name": item.name(), "as": format!("{kind:?}")}))
        })
        .collect();
    Ok(json!({
        "open": bench.is_open(),
        "design": bench.draft.as_ref().map(|(draft, name)| json!({"kind": format!("{:?}", draft.kind), "name": name})),
        "designs": designs.listed.len(),
        "steps": steps,
        "layout": format!("{:?}", bench.layout()),
        "count": bench.count,
        "cut": format!("{:?}", bench.cut),
        "bench": shop.bench.map(|(at, craft)| json!({"at": at, "craft": craft.name()})),
        "town": shop.town,
        "lapidary": shop.lapidary,
        "heat": format!("{:?}", shop.heat),
        "carried": takes,
        "makes": makes,
        "chance": checked.as_ref().ok().map(|checked| checked.planned.chance),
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
