//! `client.alchemy`: the Alchemy panel's process, after opening the panel,
//! setting its steps, putting a carried stack in a drop space (or emptying
//! one) and setting the count, if asked; as dragging would, so the panel can
//! be tested by id; it also answers the carried herb, water and oil stacks'
//! ids to put in. Start and the count's buttons are pressed with
//! `client.ui.press` (`alchemy/start`, ...). See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::alchemy::Apparatus;
use shared::id::Id;

use super::OpenAlchemy;
use super::bench::Kind;
use super::bench::{Bench, Station};
use super::spaces::{Place, drop_in, fits, swap_boxes, swap_fits};
use crate::inventory::Carried;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.alchemy", alchemy);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct AlchemyParams {
    /// Opens the panel if it is closed.
    open: bool,
    /// The steps, emptied, by apparatus names (`"Mortar"`, `"Retort"`).
    steps: Option<Vec<Apparatus>>,
    /// A stack put in a space by its widget id's name: `source`,
    /// `input.<step × 100 + n>`; no `stack` empties it.
    put: Option<PutParams>,
    /// One input box dragged onto another (`input.<step × 100 + n>` each):
    /// the two swap, or it moves into an empty one.
    swap: Option<(String, String)>,
    count: Option<u32>,
}

#[derive(Deserialize)]
struct PutParams {
    space: String,
    stack: Option<Id>,
}

fn alchemy(
    In(request): In<Option<Value>>,
    mut bench: ResMut<Bench>,
    carried: Res<Carried>,
    mut open: MessageWriter<OpenAlchemy>,
) -> BrpResult {
    let asked: AlchemyParams = params(request)?;
    if asked.open && !bench.is_open() {
        open.write(OpenAlchemy);
    }
    if let Some(steps) = asked.steps {
        bench.steps = steps.into_iter().map(Station::new).collect();
        bench.made = None;
    }
    if let Some(PutParams { space, stack }) = asked.put {
        let place = place_named(&space).ok_or_else(|| refused(format!("No space {space}")))?;
        if let Some(id) = stack
            && let Err(why) = fits(&bench, &carried.0, place, id)
        {
            return Err(refused(format!("{space} doesn't take {id}: {why}")));
        }
        drop_in(&mut bench, &carried.0, place, stack);
    }
    if let Some((from, to)) = asked.swap {
        let boxed = |name: &str| match place_named(name) {
            Some(Place::Input(step, n)) => Ok((step, n)),
            _ => Err(refused(format!("No box {name}"))),
        };
        let boxes = (boxed(&from)?, boxed(&to)?);
        if let Err(why) = swap_fits(&bench, &carried.0, boxes) {
            return Err(refused(format!("{from} can't go to {to}: {why}")));
        }
        swap_boxes(&mut bench, &carried.0, boxes);
    }
    if let Some(count) = asked.count {
        bench.count = count.max(1);
    }
    let steps: Vec<Value> = (bench.steps.iter())
        .map(|station| {
            json!({
                "apparatus": station.apparatus,
                "inputs": (station.inputs.0.iter())
                    .map(|input| json!({"stack": input.id, "as": format!("{:?}", input.kind)}))
                    .collect::<Vec<Value>>(),
                "herbs": station.all(Kind::Herb),
                "oil": station.one(Kind::Solvent),
                "alcohol": station.one(Kind::Alcohol),
                "powder": station.one(Kind::Powder),
                "solid": station.one(Kind::Solid),
                "liquids": station.all(Kind::Liquid),
                "ghosts": station.ghosts(&carried.0).len(),
            })
        })
        .collect();
    Ok(json!({
        "open": bench.is_open(),
        "source": bench.source,
        "steps": steps,
        "count": bench.count,
        "missing": bench.missing_any(&carried.0),
        "carried": {
            "herbs": (carried.0.herb_stacks().iter()).map(|h| h.stack).collect::<Vec<_>>(),
            "waters": (carried.0.water_stacks().iter()).map(|w| w.stack).collect::<Vec<_>>(),
            "oils": (carried.0.oil_stacks().iter()).map(|o| o.stack).collect::<Vec<_>>(),
        },
        "most_runs": bench.most_runs(&carried.0),
        "running": bench.running.as_ref().map(|running| running.started),
        "made": bench.made.as_ref().map(|item| format!("{:?} {:?}", item.quality, item.kind)),
    }))
}

/// A space by its widget id's name.
fn place_named(name: &str) -> Option<Place> {
    if name == "source" {
        return Some(Place::Source);
    }
    let (kind, at) = name.split_once('.')?;
    let at: usize = at.parse().ok()?;
    match kind {
        "input" => Some(Place::Input(at / 100, at % 100)),
        "ghost" => Some(Place::Ghost(at / 100, at % 100)),
        _ => None,
    }
}
